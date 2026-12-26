//! Compile the six safe, single-word binding methods into native property checks.
use std::collections::BTreeMap;

use pearlite_syn::Term;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{
    BinOp, Error, ForeignItemFn, Member, Path, Result, Token, Type, UnOp, braced, parse_quote,
};

#[derive(PartialEq)]
enum Output {
    Bool,
    Flag,
    Updated,
}

// The adapters describe calls only. All predicates come from the captured impls.
struct Adapter {
    trait_path: Option<Path>,
    method: ForeignItemFn,
    output: Output,
    call: TokenStream,
}

fn adapters() -> [Adapter; 6] {
    [
        Adapter {
            trait_path: None,
            method: parse_quote!(
                fn contains(&self, other: Self) -> bool;
            ),
            output: Output::Bool,
            call: quote!(let result = before.contains(other);),
        },
        Adapter {
            trait_path: Some(parse_quote!(core::ops::BitOr)),
            method: parse_quote!(
                fn bitor(self, other: Self) -> Self;
            ),
            output: Output::Flag,
            call: quote!(let result = before | other;),
        },
        Adapter {
            trait_path: Some(parse_quote!(core::ops::BitAnd)),
            method: parse_quote!(
                fn bitand(self, other: Self) -> Self;
            ),
            output: Output::Flag,
            call: quote!(let result = before & other;),
        },
        Adapter {
            trait_path: Some(parse_quote!(core::ops::Not)),
            method: parse_quote!(
                fn not(self) -> Self;
            ),
            output: Output::Flag,
            call: quote!(let result = !before;),
        },
        Adapter {
            trait_path: Some(parse_quote!(core::ops::BitOrAssign)),
            method: parse_quote!(
                fn bitor_assign(&mut self, other: Self);
            ),
            output: Output::Updated,
            call: quote!(let mut after = before; after |= other;),
        },
        Adapter {
            trait_path: Some(parse_quote!(core::ops::BitAndAssign)),
            method: parse_quote!(
                fn bitand_assign(&mut self, other: Self);
            ),
            output: Output::Updated,
            call: quote!(let mut after = before; after &= other;),
        },
    ]
}

// Macro path/type fragments can introduce invisible groups.
fn path(input: ParseStream) -> Result<Path> {
    let mut ty = input.parse::<Type>()?;
    while let Type::Group(g) = ty {
        ty = *g.elem;
    }
    if let Type::Path(p) = &ty
        && p.qself.is_none()
        && p.path.leading_colon.is_none()
        && p.path.segments.iter().all(|s| s.arguments.is_none())
    {
        return Ok(p.path.clone());
    }
    Err(Error::new_spanned(
        ty,
        "expected a plain flag or trait path",
    ))
}

struct Declarations(TokenStream);

impl Parse for Declarations {
    fn parse(input: ParseStream) -> Result<Self> {
        let adapters = adapters();
        let mut types = BTreeMap::new();
        while !input.is_empty() {
            input.parse::<Token![impl]>()?;
            let first = path(input)?;
            let (trait_path, ty) = if input.peek(Token![for]) {
                input.parse::<Token![for]>()?;
                (Some(first), path(input)?)
            } else {
                (None, first)
            };
            let name = ty
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            if !name.starts_with("windows::") || ty.segments.len() < 3 {
                return Err(Error::new_spanned(
                    ty,
                    "expected a projected windows flag type",
                ));
            }

            let body;
            braced!(body in input);
            let mut method: ForeignItemFn = body.parse()?;
            if !body.is_empty() {
                return Err(body.error("expected a single method per external impl"));
            }
            let attrs = std::mem::take(&mut method.attrs);
            let Some(adapter) = adapters
                .iter()
                .find(|a| a.trait_path == trait_path && a.method == method)
            else {
                return Err(Error::new_spanned(
                    method,
                    "unsupported flag method or trait",
                ));
            };
            let [attr] = attrs.as_slice() else {
                return Err(Error::new_spanned(
                    method,
                    "expected exactly one ensures clause",
                ));
            };
            if !attr.path().is_ident("ensures") {
                return Err(Error::new_spanned(
                    attr,
                    "only ensures is supported for flags",
                ));
            }
            let term: Term = attr.parse_args()?;
            let mut monitor = Monitor {
                adapter,
                observed: false,
            };
            let (sort, predicate) = monitor.lower(&term)?;
            if sort != Sort::Bool || !monitor.observed {
                return Err(Error::new_spanned(
                    term,
                    "expected a predicate on the result or final receiver",
                ));
            }

            let call = &adapter.call;
            let id = method.sig.ident.to_string();
            let check = quote! {{
                #call
                proptest::prop_assert!(#predicate, "{}::{} failed for {:?}, {:?}", #name, #id, before, other);
            }};
            let (_, checks) = types.entry(name).or_insert_with(|| (ty, BTreeMap::new()));
            if checks.insert(id, check).is_some() {
                return Err(Error::new_spanned(method, "duplicate flag method"));
            }
        }
        if types.is_empty() {
            return Err(input.error("no external flag contracts"));
        }

        let mut tests = TokenStream::new();
        for (index, (name, (ty, checks))) in types.into_iter().enumerate() {
            if checks.len() != adapters.len() {
                return Err(Error::new_spanned(ty, "incomplete set of flag methods"));
            }
            let test = format_ident!(
                "flag_{}_{}",
                index,
                ty.segments
                    .last()
                    .unwrap()
                    .ident
                    .to_string()
                    .trim_start_matches("r#")
                    .to_ascii_lowercase()
            );
            let methods = checks.keys();
            let checks = checks.values();
            tests.extend(quote! {
                #[test]
                fn #test() {
                    use #ty as F;
                    crate::flag_cases(#name, &[#(#methods),*], |seed_a: u64, seed_b: u64| {
                        let before = F(seed_a as _);
                        let other = F(seed_b as _);
                        #(#checks)*
                        Ok(())
                    });
                }
            });
        }
        Ok(Self(tests))
    }
}

pub fn compile(tokens: TokenStream) -> Result<TokenStream> {
    Ok(syn::parse2::<Declarations>(tokens)?.0)
}

#[derive(PartialEq)]
enum Sort {
    Word,
    Bool,
}

struct Monitor<'a> {
    adapter: &'a Adapter,
    observed: bool,
}

fn peel(mut t: &Term) -> &Term {
    loop {
        match t {
            Term::Paren(p) => t = &p.expr,
            Term::Group(g) => t = &g.expr,
            _ => return t,
        }
    }
}

fn variable(t: &Term, name: &str) -> bool {
    matches!(peel(t), Term::Path(p) if p.inner.qself.is_none()
        && p.inner.attrs.is_empty() && p.inner.path.is_ident(name))
}

impl Monitor<'_> {
    fn lower(&mut self, t: &Term) -> Result<(Sort, TokenStream)> {
        use Sort::{Bool, Word};
        match peel(t) {
            Term::Binary(b) => {
                let (l, left) = self.lower(&b.left)?;
                let (r, right) = self.lower(&b.right)?;
                let op = &b.op;
                let kind = match op {
                    BinOp::Eq(_) if l == r => Bool,
                    BinOp::BitAnd(_) | BinOp::BitOr(_) if l == Word && r == Word => Word,
                    _ => return Err(Error::new_spanned(t, "invalid flag operator or operands")),
                };
                return Ok((kind, quote!((#left) #op (#right))));
            }
            Term::Unary(u) if matches!(u.op, UnOp::Not(_)) => {
                let (kind, inner) = self.lower(&u.expr)?;
                if kind == Word {
                    return Ok((Word, quote!(!(#inner))));
                }
            }
            Term::Field(f) if matches!(&f.member, Member::Unnamed(n) if n.index == 0) => {
                if variable(&f.base, "self") {
                    return Ok((Word, quote!(before.0)));
                }
                if variable(&f.base, "other") && self.adapter.method.sig.inputs.len() == 2 {
                    return Ok((Word, quote!(other.0)));
                }
                if variable(&f.base, "result") && self.adapter.output == Output::Flag {
                    self.observed = true;
                    return Ok((Word, quote!(result.0)));
                }
                if let Term::Final(final_value) = peel(&f.base)
                    && variable(&final_value.term, "self")
                    && self.adapter.output == Output::Updated
                {
                    self.observed = true;
                    return Ok((Word, quote!(after.0)));
                }
            }
            _ if variable(t, "result") && self.adapter.output == Output::Bool => {
                self.observed = true;
                return Ok((Bool, quote!(result)));
            }
            _ => {}
        }
        Err(Error::new_spanned(t, "unsupported flag expression"))
    }
}
