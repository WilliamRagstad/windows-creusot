//! Translate external declarations into typed inputs, generators, calls and checks.
mod bounds;
mod expr;

use expr::Kind;
use pearlite_syn::Term;
use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, format_ident, quote};
use std::collections::{BTreeMap, BTreeSet};
use syn::parse::{Parse, ParseStream};
use syn::{Error, FnArg, ForeignItemFn, Pat, Result, ReturnType, Token, Type, braced, parse_quote};

struct Declarations(Vec<(Vec<Ident>, ForeignItemFn)>);

impl Parse for Declarations {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut items = Self(Vec::new());
        items.collect(input, &mut Vec::new())?;
        if items.0.is_empty() {
            return Err(input.error("no external contracts"));
        }
        Ok(items)
    }
}

impl Declarations {
    fn collect(&mut self, input: ParseStream, path: &mut Vec<Ident>) -> Result<()> {
        while !input.is_empty() {
            if input.peek(Token![mod]) {
                input.parse::<Token![mod]>()?;
                path.push(input.parse()?);
                let body;
                braced!(body in input);
                self.collect(&body, path)?;
                path.pop();
            } else {
                self.0.push((path.clone(), input.parse()?));
            }
        }
        Ok(())
    }
}

pub fn compile(tokens: TokenStream) -> Result<TokenStream> {
    let Declarations(items) = syn::parse2(tokens)?;
    let mut names = BTreeSet::new();
    let mut definitions = Vec::new();
    let mut registrations = Vec::new();
    for (path, item) in items {
        let name = &item.sig.ident;
        if !names.insert(name.to_string()) {
            return Err(Error::new_spanned(name, "duplicate contract name"));
        }
        definitions.push(
            compile_item(&path, &item)
                .map_err(|e| Error::new_spanned(name, format!("{name}: {e}")))?,
        );
        registrations.push(quote!(crate::runtime::descriptor::<#name>()));
    }
    Ok(quote! {
        use proptest::strategy::{BoxedStrategy, Just, Strategy};
        use crate::runtime::Contract;
        #(#definitions)*
        pub fn suite() -> Vec<crate::runtime::Descriptor> {
            vec![#(#registrations),*]
        }
    })
}

// Only these bindings have been reviewed for calls from safe, owned inputs.
// This list contains no expected values or precondition constants.
fn reviewed(path: &[Ident], name: &Ident, kinds: &[Kind]) -> bool {
    use Kind::*;
    if matches!(path, [a,b,c,d] if a == "windows" && b == "Win32" && c == "System" && d == "WindowsProgramming")
    {
        return name == "MulDiv" && kinds == [I32, I32, I32];
    }
    matches!(path, [a,b,c] if a == "windows" && b == "Win32" && c == "Globalization")
        && matches!(
            (name.to_string().as_str(), kinds),
            ("MultiByteToWideChar", [U32, Flags, Bytes, Output])
                | ("LCIDToLocaleName", [U32, Output, U32])
        )
}

struct Param {
    id: Ident,
    kind: Kind,
}

impl Param {
    fn parse(arg: &FnArg) -> Result<Self> {
        let FnArg::Typed(p) = arg else {
            return Err(Error::new_spanned(arg, "expected typed argument"));
        };
        let Pat::Ident(binding) = &*p.pat else {
            return Err(Error::new_spanned(arg, "expected parameter name"));
        };
        let id = binding.ident.clone();
        if !p.attrs.is_empty() || *p.pat != parse_quote!(#id) || id == "result" {
            return Err(Error::new_spanned(arg, "invalid parameter binding"));
        }
        let types: [(Type, Kind); 5] = [
            (parse_quote!(u32), Kind::U32),
            (parse_quote!(i32), Kind::I32),
            (parse_quote!(MULTI_BYTE_TO_WIDE_CHAR_FLAGS), Kind::Flags),
            (parse_quote!(&[u8]), Kind::Bytes),
            (parse_quote!(Option<&mut [u16]>), Kind::Output),
        ];
        let Some((_, kind)) = types.into_iter().find(|(t, _)| t == p.ty.as_ref()) else {
            return Err(Error::new_spanned(arg, "unsupported Win32 argument type"));
        };
        Ok(Self { id, kind })
    }

    fn strategy(&self, (lo, hi): (i128, i128)) -> TokenStream {
        // infer intersects with the domain of each argument before conversion.
        fn scalar<T: ToTokens + PartialEq>(lo: T, hi: T) -> TokenStream {
            if lo == hi {
                quote!(Just(#lo))
            } else {
                quote!((#lo..=#hi))
            }
        }
        match self.kind {
            Kind::U32 | Kind::Flags => scalar(lo as u32, hi as u32),
            Kind::I32 => scalar(lo as i32, hi as i32),
            Kind::Bytes | Kind::Output => {
                let (lo, hi) = (lo as usize, hi as usize);
                let generator = if self.kind == Kind::Bytes {
                    quote!(bytes)
                } else {
                    quote!(output)
                };
                quote!(crate::strategies::#generator(#lo, #hi))
            }
        }
    }
}

fn compile_item(path: &[Ident], item: &ForeignItemFn) -> Result<TokenStream> {
    let sig = &item.sig;
    let name = &sig.ident;
    if sig.unsafety.is_none()
        || sig.abi.is_some()
        || sig.constness.is_some()
        || sig.asyncness.is_some()
        || sig.generics != syn::Generics::default()
        || sig.variadic.is_some()
        || item.vis != syn::Visibility::Inherited
        || !matches!(&sig.output, ReturnType::Type(_, t) if **t == parse_quote!(i32))
    {
        return Err(Error::new_spanned(sig, "expected unsafe fn returning i32"));
    }
    let params = sig
        .inputs
        .iter()
        .map(Param::parse)
        .collect::<Result<Vec<_>>>()?;
    let kinds = params.iter().map(|p| p.kind).collect::<Vec<_>>();
    if !reviewed(path, name, &kinds) {
        return Err(Error::new_spanned(
            sig,
            "unreviewed Win32 call or signature",
        ));
    }
    let env = params
        .iter()
        .map(|p| (p.id.to_string(), p.kind))
        .collect::<BTreeMap<_, _>>();
    if env.len() != params.len() {
        return Err(Error::new_spanned(sig, "duplicate parameter name"));
    }
    let mut requires = Vec::new();
    let mut ensures = Vec::new();
    for attr in &item.attrs {
        if attr.path().is_ident("requires") {
            requires.push(attr.parse_args::<Term>()?);
        } else if attr.path().is_ident("ensures") {
            ensures.push(attr.parse_args::<Term>()?);
        } else if !attr.path().is_ident("doc") {
            return Err(Error::new_spanned(attr, "unsupported contract attribute"));
        }
    }
    if ensures.is_empty() {
        return Err(Error::new_spanned(sig, "contract has no ensures"));
    }
    let pre = requires
        .iter()
        .map(|t| expr::lower(t, &env, false))
        .collect::<Result<Vec<_>>>()?;
    let post = ensures
        .iter()
        .map(|t| {
            if let Some((hyp, cons)) = expr::top_implication(t) {
                let guard = expr::lower(hyp, &env, true)?;
                let check = expr::lower(cons, &env, true)?;
                Ok(quote!(if #guard { Some(#check) } else { None }))
            } else {
                let check = expr::lower(t, &env, true)?;
                Ok(quote!(Some(#check)))
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let mut limits = bounds::infer(&env, &requires)?;
    let aliases = bounds::unify(&env, &requires, &mut limits)?;
    let max = bounds::MAX_ELEMENTS;
    let mut fields = Vec::new();
    let mut bindings = Vec::new();
    let mut budget = Vec::new();
    let mut generators = Vec::new();
    let mut args = Vec::new();
    let mut setup = Vec::new();
    let mut draws = Vec::new();
    let mut init = Vec::new();
    for p in &params {
        let id = &p.id;
        let (ty, arg) = match p.kind {
            Kind::U32 => (quote!(u32), quote!(self.#id)),
            Kind::I32 => (quote!(i32), quote!(self.#id)),
            Kind::Flags => (
                quote!(u32),
                quote!(::windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS(self.#id)),
            ),
            Kind::Bytes => {
                budget.push(quote!(self.#id.len() <= #max));
                (quote!(Vec<u8>), quote!(&self.#id))
            }
            Kind::Output => {
                let buf = format_ident!("buffer_{}", id);
                budget.push(quote!(self.#id.unwrap_or(0) <= #max));
                setup.push(quote!(let mut #buf = self.#id.map(|n| vec![0u16; n.max(1)]);));
                (
                    quote!(Option<usize>),
                    quote!(#buf.as_mut().map(|b| &mut b[..self.#id.unwrap()])),
                )
            }
        };
        fields.push(quote!(pub #id: #ty));
        bindings.push(if p.kind == Kind::Bytes {
            quote!(let #id = self.#id.as_slice();)
        } else {
            quote!(let #id = self.#id;)
        });
        args.push(arg);
        if let Some(source) = aliases.get(&id.to_string()) {
            let from: Ident = syn::parse_str(source)?;
            init.push(quote!(#id: #from));
        } else {
            generators.push(p.strategy(limits[&id.to_string()]));
            draws.push(id);
            init.push(quote!(#id));
        }
    }
    let within_budget = if budget.is_empty() {
        quote!(true)
    } else {
        quote!(#(#budget)&&*)
    };
    let clause = |t: &Term| t.to_token_stream().to_string().replace("== >", "==>");
    let pre_names = requires.iter().map(clause);
    let post_names = ensures.iter().map(clause);
    let smoke = format_ident!("properties_{}", name.to_string().to_lowercase());
    Ok(quote! {
        #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct #name { #(#fields),* }

        impl Contract for #name {
            const NAME: &'static str = stringify!(#name);
            const REQUIRES: &'static [&'static str] = &[#(#pre_names),*];
            const ENSURES: &'static [&'static str] = &[#(#post_names),*];

            fn strategy() -> BoxedStrategy<Self> {
                (#(#generators,)*)
                    .prop_map(|(#(#draws,)*)| Self { #(#init),* })
                    .prop_filter("requires", |input| input.accepts())
                    .boxed()
            }
            fn in_budget(&self) -> bool { #within_budget }

            #[allow(unused_variables)]
            fn requires(&self) -> Vec<bool> {
                #(#bindings)*
                vec![#(#pre),*]
            }

            #[allow(unused_variables)]
            fn ensures(&self, result: i32) -> Vec<Option<bool>> {
                #(#bindings)*
                vec![#(#post),*]
            }

            #[cfg(windows)]
            fn invoke(&self) -> i32 {
                assert!(self.accepts(), "rejected before native invocation");
                #(#setup)*
                // SAFETY: reviewed paths only. Each mutable slice owns its storage,
                // lengths fit i32 and zero-capacity slices retain a backing allocation.
                unsafe { ::#(#path::)*#name(#(#args),*) }
            }
        }
        #[cfg(test)]
        #[test]
        fn #smoke() {
            crate::runtime::smoke::<#name>();
        }
    })
}
