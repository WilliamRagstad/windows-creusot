//! Compile the pinned ICU subset of metadata/contracts.json, whose clauses
//! are captured from extern_spec!. Reject new operations until reviewed.
use pearlite_syn::{Term, TermBlock, TermStmt};
use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{env, fs, path::PathBuf};
use syn::{BinOp, FnArg, Lit, Member, Pat, ReturnType, Signature, Type, UnOp};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Form {
    Scalar,
    Enum,
    Ptr,
    StringPtr,
    Callback,
}

fn form(ty: &Type) -> Form {
    if matches!(ty, Type::Ptr(_)) {
        return Form::Ptr;
    }
    let Type::Path(p) = ty else {
        panic!("unsupported ICU type")
    };
    match p.path.segments.last().unwrap().ident.to_string().as_str() {
        "i8" | "u16" | "i32" | "u32" => Form::Scalar,
        "PCSTR" | "PCWSTR" => Form::StringPtr,
        "UNESCAPE_CHAR_AT" => Form::Callback,
        "UCharDirection"
        | "UErrorCode"
        | "UProperty"
        | "UPropertyNameChoice"
        | "UBlockCode"
        | "UCPMapRangeOption"
        | "UScriptCode"
        | "UScriptUsage"
        | "USetSpanCondition" => Form::Enum,
        _ => panic!("unsupported ICU type {}", ty.to_token_stream()),
    }
}

// Capture addresses only. The generated predicates never read through a raw pointer.
fn observe(id: &Ident, shape: Form) -> TokenStream {
    match shape {
        Form::Scalar => quote!(i128::from(#id)),
        Form::Enum => quote!(i128::from(#id.0)),
        Form::Ptr => quote!(#id.addr() as i128),
        Form::StringPtr => quote!(#id.0.addr() as i128),
        Form::Callback => quote!(i128::from(#id.is_some())),
    }
}

struct Lower {
    names: BTreeMap<String, (Form, TokenStream)>,
    guards: u32,
}

impl Lower {
    fn block(&mut self, b: &TermBlock) -> TokenStream {
        match b.stmts.as_slice() {
            [TermStmt::Expr(t)] => self.term(t),
            _ => panic!("expected a block with one Pearlite expression"),
        }
    }

    fn variable(&self, t: &Term) -> (Form, TokenStream) {
        let Term::Path(p) = t else {
            panic!("expected ICU argument")
        };
        let name = p
            .inner
            .path
            .get_ident()
            .expect("expected ICU name")
            .to_string();
        self.names[&name].clone()
    }

    fn term(&mut self, t: &Term) -> TokenStream {
        match t {
            Term::View(v) => self.term(&v.term),
            Term::Paren(p) => self.term(&p.expr),
            Term::Group(g) => self.term(&g.expr),
            Term::Lit(l) => {
                let Lit::Int(n) = &l.lit else {
                    panic!("expected integer literal")
                };
                let n: i128 = n.base10_parse().unwrap();
                quote!(#n)
            }
            Term::Unary(u) => {
                let v = self.term(&u.expr);
                match u.op {
                    UnOp::Not(_) => quote!(!(#v)),
                    UnOp::Neg(_) => quote!(-(#v)),
                    _ => panic!("unsupported unary operator"),
                }
            }
            Term::Binary(b) => {
                let (l, r) = (self.term(&b.left), self.term(&b.right));
                let op = &b.op;
                match op {
                    BinOp::And(_)
                    | BinOp::Or(_)
                    | BinOp::Lt(_)
                    | BinOp::Le(_)
                    | BinOp::Gt(_)
                    | BinOp::Ge(_)
                    | BinOp::Eq(_)
                    | BinOp::Ne(_)
                    | BinOp::Add(_)
                    | BinOp::Sub(_)
                    | BinOp::Mul(_)
                    | BinOp::BitAnd(_) => quote!((#l) #op (#r)),
                    BinOp::Div(_) => quote!((#l).div_euclid(#r)),
                    BinOp::Rem(_) => quote!((#l).rem_euclid(#r)),
                    _ => panic!("unsupported binary operator"),
                }
            }
            Term::Impl(i) => {
                let l = self.term(&i.hyp);
                let r = self.term(&i.cons);
                let mask = 1u64
                    .checked_shl(self.guards)
                    .expect("too many implications");
                self.guards += 1;
                quote!({ if #l { *seen |= #mask; #r } else { true } })
            }
            Term::If(i) => {
                let cond = self.term(&i.cond);
                let yes = self.block(&i.then_branch);
                let no = self.term(&i.else_branch.as_ref().unwrap().1);
                quote!(if #cond { #yes } else { #no })
            }
            Term::Block(b) => self.block(b),
            Term::Field(f) if matches!(&f.member,Member::Unnamed(n) if n.index == 0) => {
                let (shape, value) = self.variable(&f.base);
                assert!(matches!(shape, Form::Enum | Form::StringPtr));
                value
            }
            Term::MethodCall(m) if m.args.is_empty() && m.turbofish.is_none() => {
                let p = match &*m.receiver {
                    Term::Field(f) if matches!(&f.member,Member::Unnamed(n) if n.index == 0) => {
                        let (shape, value) = self.variable(&f.base);
                        assert!(shape == Form::StringPtr);
                        value
                    }
                    t => {
                        let (shape, value) = self.variable(t);
                        assert!(shape == Form::Ptr);
                        value
                    }
                };
                match m.method.to_string().as_str() {
                    "addr_logic" => p,
                    "is_null_logic" => quote!(#p == 0),
                    _ => panic!("unsupported pointer method"),
                }
            }
            Term::Path(p) if p.inner.path == syn::parse_quote!(usize::MAX) => {
                quote!(usize::MAX as i128)
            }
            Term::Path(p) if p.inner.path == syn::parse_quote!(i32::MAX) => {
                quote!(i128::from(i32::MAX))
            }
            Term::Path(p) if p.inner.path.is_ident("None") => quote!(0i128),
            Term::Path(_) => self.variable(t).1,
            _ => panic!("unsupported ICU expression: {}", t.to_token_stream()),
        }
    }

    fn compile(&mut self, clauses: &Value) -> TokenStream {
        let body = clauses.as_array().unwrap().iter().map(|clause| {
            let text = clause.as_str().unwrap();
            let expr = self.term(&syn::parse_str(text).unwrap());
            quote! { if !(#expr) { return Err(#text); } }
        });
        quote! { #(#body)* Ok(()) }
    }
}

fn main() {
    const CAPTURE: &str = "../../metadata/contracts.json";
    println!("cargo:rerun-if-changed={CAPTURE}");
    let metadata: Value = serde_json::from_slice(&fs::read(CAPTURE).unwrap()).unwrap();
    assert_eq!(metadata["version"], "0.101.0");
    println!("cargo:rerun-if-env-changed=ICU_ABSENT");
    let absent = env::var("ICU_ABSENT").unwrap_or_default();
    let mut callers = vec![];
    let mut contracts = vec![];
    for api in metadata["apis"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["feature"] == "proof-win32-icu")
    {
        let sig: Signature = syn::parse_str(api["signature"].as_str().unwrap()).unwrap();
        let name = &sig.ident;
        let id = api["id"].as_str().unwrap();
        assert_eq!(id, format!("windows::Win32::Globalization::{name}"));
        let ReturnType::Type(_, ret) = &sig.output else {
            panic!("expected ICU result")
        };
        let mut lower = Lower {
            names: BTreeMap::new(),
            guards: 0,
        };
        let mut params = vec![];
        let mut args = vec![];
        let mut views = vec![];
        for input in &sig.inputs {
            let FnArg::Typed(p) = input else { panic!() };
            let Pat::Ident(i) = &*p.pat else { panic!() };
            let key = &i.ident;
            // Each generic Param has a single concrete PCSTR or PCWSTR witness.
            let mut ty = *p.ty.clone();
            for generic in sig.generics.type_params() {
                let name = &generic.ident;
                if ty == syn::parse_quote!(#name) {
                    let bound: syn::TypeParam =
                        syn::parse_quote!(#name: windows::core::Param<windows::core::PCSTR>);
                    ty = if generic == &bound {
                        syn::parse_quote!(windows::core::PCSTR)
                    } else {
                        let wide: syn::TypeParam =
                            syn::parse_quote!(#name: windows::core::Param<windows::core::PCWSTR>);
                        assert!(generic == &wide, "unexpected projected ICU parameter");
                        syn::parse_quote!(windows::core::PCWSTR)
                    };
                }
            }
            let index = args.len();
            params.push(quote!(#key: #ty));
            args.push(key);
            views.push(observe(key, form(&ty)));
            lower
                .names
                .insert(key.to_string(), (form(&ty), quote!(args[#index])));
        }
        let pre = lower.compile(&api["requires"]);
        lower.guards = 0;
        lower
            .names
            .insert("result".into(), (form(ret), quote!(result)));
        let post = lower.compile(&api["ensures"]);
        let mask = (1u64 << lower.guards) - 1;
        let index = callers.len();
        let result = observe(&syn::parse_quote!(result), form(ret));
        let n_args = args.len();
        let available = !absent.split(',').any(|entry| entry == name.to_string());
        contracts.push(quote! {
            Contract {
                id: #id, guards: #mask, available: #available,
                pre: |args, seen| { assert_eq!(args.len(), #n_args); #pre },
                post: |args, result, seen| { assert_eq!(args.len(), #n_args); #post },
            }
        });
        if !available {
            // Unavailable imports must not be referenced by this image.
            // Fixtures can omit a call, but can never read a synthetic result.
            callers.push(quote! {
                #[allow(unused_variables, dead_code)]
                unsafe fn #name(&mut self, #(#params),*) {}
            });
            continue;
        }
        callers.push(quote!{
            unsafe fn #name(&mut self, #(#params),*) -> #ret {
                let contract = &CONTRACTS[#index];
                let args = [#(#views),*];
                if let Err(failed) = (contract.pre)(&args, &mut 0) {
                    panic!("{} fixture {:?} violates requires {}", contract.id, args, failed);
                }
                let result = unsafe { icu::#name(#(#args),*) };
                if let Err(failed) = (contract.post)(&args, #result, &mut self.seen[#index]) {
                    panic!("{}({:?}) returned {:?}, violates ensures {}", contract.id, args, #result, failed);
                }
                self.calls[#index] += 1;
                result
            }
        });
    }
    assert_eq!(callers.len(), 93, "review the new ICU capture and fixtures");
    for (flag, entry) in [
        ("icu_map", "ucpmap_getRange"),
        ("icu_trie", "ucptrie_getRange"),
        ("icu_mutable", "umutablecptrie_getRange"),
    ] {
        println!("cargo:rustc-check-cfg=cfg({flag})");
        if !absent.split(',').any(|s| s == entry) {
            println!("cargo:rustc-cfg={flag}");
        }
    }
    let generated = quote! {
        // Each independent check returns early. Keep the captured comparison
        // structure intact even when two comparisons express a closed range.
        #[allow(unused_variables, unused_parens, clippy::possible_missing_else, clippy::manual_range_contains)]
        static CONTRACTS: [Contract;93] = [#(#contracts),*];
        #[cfg(windows)]
        #[allow(non_snake_case,clippy::too_many_arguments)]
        impl Suite { #(#callers)* }
    };
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("suite.rs"),
        generated.to_string(),
    )
    .unwrap();
}
