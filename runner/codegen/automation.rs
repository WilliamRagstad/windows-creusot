//! Test only scalar OLE conversions whose Rust projection is a Result.
//! Neither pointer-based conversions nor COM object calls enter this adapter.
use super::{Declarations, expr};
use pearlite_syn::Term;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use std::collections::BTreeSet;
use syn::{BinOp, Error, Member, Pat, Result, parse_quote};

fn integer(code: &str) -> Option<Ident> {
    let name = match code {
        "I1" => "i8",
        "I2" => "i16",
        "I4" => "i32",
        "I8" => "i64",
        "UI1" => "u8",
        "UI2" => "u16",
        "UI4" => "u32",
        "UI8" => "u64",
        _ => return None,
    };
    Some(format_ident!("{name}"))
}

struct Monitor<'a> {
    output: &'a Ident,
    variant: bool,
    observed: bool,
}

impl Monitor<'_> {
    fn value(&mut self, t: &Term) -> Result<TokenStream> {
        if let Ok(n) = expr::integer_literal(t) {
            return Ok(quote!(#n));
        }
        let Term::View(v) = expr::peel(t) else {
            return Err(Error::new_spanned(t, "expected an integer view"));
        };
        let term = expr::peel(&v.term);
        if expr::name(term).is_some_and(|id| id == "x") {
            return Ok(quote!(i128::from(x)));
        }
        let y = self.output;
        let output = if self.variant
            && matches!(term, Term::Field(f)
            if matches!(&f.member, Member::Unnamed(n) if n.index == 0) && expr::name(&f.base) == Some(y))
        {
            quote!(#y.0)
        } else if !self.variant && expr::name(term) == Some(y) {
            quote!(#y)
        } else {
            return Err(Error::new_spanned(t, "unsupported conversion result"));
        };
        self.observed = true;
        Ok(quote!(i128::from(#output)))
    }

    fn predicate(&mut self, t: &Term) -> Result<TokenStream> {
        let Term::Binary(b) = expr::peel(t) else {
            return Err(Error::new_spanned(t, "expected a comparison"));
        };
        let op = &b.op;
        let (l, r) = match op {
            BinOp::And(_) | BinOp::Or(_) => (self.predicate(&b.left)?, self.predicate(&b.right)?),
            BinOp::Eq(_) | BinOp::Ne(_) => (self.value(&b.left)?, self.value(&b.right)?),
            _ => return Err(Error::new_spanned(t, "unsupported conversion operator")),
        };
        Ok(quote!((#l #op #r)))
    }
}

fn monitor(term: Term, variant: bool) -> Result<TokenStream> {
    if let Term::Match(m) = expr::peel(&term)
        && expr::name(&m.expr).is_some_and(|id| id == "result")
        && let [ok, err] = m.arms.as_slice()
        && ok.guard.is_none()
        && err.guard.is_none()
        && let Pat::TupleStruct(pat) = &ok.pat
        && pat.elems.len() == 1
        && let Pat::Ident(syn::PatIdent { ident: name, .. }) = &pat.elems[0]
        && name != "x"
        && name != "result"
        && ok.pat == parse_quote!(Ok(#name))
        && err.pat == parse_quote!(Err(_))
        && matches!(expr::peel(&err.body), Term::Lit(l) if matches!(&l.lit, syn::Lit::Bool(b) if b.value))
    {
        let mut compiler = Monitor {
            output: name,
            variant,
            observed: false,
        };
        let predicate = compiler.predicate(&ok.body)?;
        if compiler.observed {
            return Ok(
                quote!(match result { Ok(#name) => { successes.set(successes.get()+1); #predicate }, Err(_) => true }),
            );
        }
    }
    Err(Error::new_spanned(
        term,
        "expected an exhaustive Result match observing the output",
    ))
}

pub fn compile(input: TokenStream) -> Result<TokenStream> {
    let Declarations(items) = syn::parse2(input)?;
    let mut names = BTreeSet::new();
    let mut tests = TokenStream::new();
    for (path, mut function) in items {
        let api = function.sig.ident.clone();
        let name = api.to_string();
        let unsupported = || Error::new_spanned(&api, "unsupported scalar conversion");
        let (to, from) = name
            .strip_prefix("Var")
            .and_then(|s| s.split_once("From"))
            .ok_or_else(unsupported)?;
        let src = integer(from).ok_or_else(unsupported)?;
        let dst = if to == "Bool" {
            format_ident!("VARIANT_BOOL")
        } else {
            integer(to).ok_or_else(unsupported)?
        };
        let attrs = std::mem::take(&mut function.attrs);
        let [attr] = attrs.as_slice() else {
            return Err(unsupported());
        };
        if !path
            .iter()
            .map(Ident::to_string)
            .eq(["windows", "Win32", "System", "Ole"])
            || !names.insert(name.clone())
            || !attr.path().is_ident("ensures")
            || function != parse_quote!(unsafe fn #api(x: #src) -> WinResult<#dst>;)
        {
            return Err(unsupported());
        }
        let check = monitor(attr.parse_args()?, to == "Bool")?;
        let test = format_ident!("check_{api}");
        let input = if from == "UI8" {
            quote!(word)
        } else {
            quote!(word as #src)
        };
        tests.extend(quote! {
            #[test]
            #[allow(non_snake_case, unused_parens)]
            fn #test() {
                let successes = std::cell::Cell::new(0usize);
                conversion_cases(#name, |word| {
                    let x = #input;
                    // Only the reviewed, by-value OLE conversion family can reach this call.
                    let result: windows::core::Result<#dst> = unsafe { windows::Win32::System::Ole::#api(x) };
                    let holds = #check;
                    proptest::prop_assert!(holds, "{}({:?}) violated its postcondition", #name, x);
                    Ok(())
                });
                assert!(successes.get() > 0, "{} never exercised its Ok branch", #name);
            }
        });
    }
    Ok(tests)
}
