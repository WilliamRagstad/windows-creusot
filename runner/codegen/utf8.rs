//! A witness for the one unbounded sequence relation supported by the runner.
//!
//! The partition in `transcodes` consumes exactly one canonical UTF-8 scalar
//! and the matching UTF-16 scalar per step. The first byte fixes each step's
//! width, so invalid input has no witness and valid input has exactly one,
//! including the empty sequence. This lets us eliminate an existential even
//! under negation. The surrounding predicates are compiled from their bodies.

use pearlite_syn::Term;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Error, Expr, Result, Signature, parse_quote};
use windows_creusot::LogicDefinition;

/// Gate the optimization on the full reviewed relation and both dependencies.
/// A change must disable this optimization until uniqueness is reviewed again.
/// Pearlite terms lack Eq. Compare their emitted token trees via syn, preserving
/// delimiters and ignoring spans, whitespace and documentation.
pub(super) fn validate(defs: &[LogicDefinition]) -> Result<()> {
    let imports: [syn::ItemUse; 2] = [
        parse_quote!(
            use creusot_std::prelude::*;
        ),
        parse_quote!(
            use windows::Win32::Globalization::{
                HIGH_SURROGATE_END, HIGH_SURROGATE_START, LOW_SURROGATE_END, LOW_SURROGATE_START,
            };
        ),
    ];
    let logic: syn::Attribute = parse_quote!(#[logic(open)]);
    let expected: [(Signature, Term); 3] = [
        (
            parse_quote!(fn transcodes(bytes: Seq<u8>, units: Seq<u16>) -> bool),
            parse_quote! {
                exists<b: Seq<Int>, w: Seq<Int>>
                    b.len() > 0 && b.len() == w.len() && b[0] == 0 && w[0] == 0
                    && b[b.len() - 1] == bytes.len() && w[w.len() - 1] == units.len()
                    && (forall<i: Int> 0 <= i && i + 1 < b.len() ==>
                        0 <= b[i] && b[i] < b[i + 1] && b[i + 1] <= bytes.len()
                        && 0 <= w[i] && w[i] < w[i + 1] && w[i + 1] <= units.len()
                        && (exists<c: Int> wide_scalar(units.subsequence(w[i], w[i + 1]), c)
                            && byte_encoding(bytes.subsequence(b[i], b[i + 1]), c)))
            },
        ),
        (
            parse_quote!(fn wide_scalar(units: Seq<u16>, scalar: Int) -> bool),
            parse_quote! {
                (units.len() == 1 && scalar == units[0]@
                    && (scalar < HIGH_SURROGATE_START@ || LOW_SURROGATE_END@ < scalar))
                || (units.len() == 2
                    && HIGH_SURROGATE_START@ <= units[0]@ && units[0]@ <= HIGH_SURROGATE_END@
                    && LOW_SURROGATE_START@ <= units[1]@ && units[1]@ <= LOW_SURROGATE_END@
                    && scalar == u16::MAX@ + 1 + (units[0]@ - HIGH_SURROGATE_START@) * 1024
                        + units[1]@ - LOW_SURROGATE_START@)
            },
        ),
        (
            parse_quote!(fn byte_encoding(bytes: Seq<u8>, scalar: Int) -> bool),
            parse_quote! {
                if scalar < 0x80 {
                    bytes.len() == 1 && bytes[0]@ == scalar
                } else if scalar < 0x800 {
                    bytes.len() == 2 && bytes[0]@ == 0xc0 + scalar / 64
                        && bytes[1]@ == 0x80 + scalar % 64
                } else if scalar <= u16::MAX@ {
                    bytes.len() == 3 && bytes[0]@ == 0xe0 + scalar / 64 / 64
                        && bytes[1]@ == 0x80 + scalar / 64 % 64
                        && bytes[2]@ == 0x80 + scalar % 64
                } else {
                    bytes.len() == 4 && bytes[0]@ == 0xf0 + scalar / 64 / 64 / 64
                        && bytes[1]@ == 0x80 + scalar / 64 / 64 % 64
                        && bytes[2]@ == 0x80 + scalar / 64 % 64
                        && bytes[3]@ == 0x80 + scalar % 64
                }
            },
        ),
    ];
    for (sig, body) in expected {
        let error = || {
            Error::new_spanned(
                &sig,
                format!(
                    "unsupported UTF-8 relation: missing, ambiguous or changed crate::models::utf8::{}",
                    sig.ident
                ),
            )
        };
        let mut matches = defs
            .iter()
            .filter(|d| d.sig.ident == sig.ident && d.path.iter().eq(["crate", "models", "utf8"]));
        let def = matches.next().ok_or_else(error)?;
        if matches.next().is_some()
            || def.sig != sig
            || def.imports != imports
            || !def
                .attrs
                .iter()
                .filter(|a| !a.path().is_ident("doc"))
                .eq([&logic])
            || Expr::Verbatim(def.body.as_ref().ok_or_else(error)?.to_token_stream())
                != Expr::Verbatim(body.to_token_stream())
        {
            return Err(error());
        }
    }
    Ok(())
}

pub(super) fn witness(bytes: TokenStream) -> TokenStream {
    quote! {
        ::std::str::from_utf8(#bytes).ok()
            .map(|s| s.encode_utf16().collect::<::std::vec::Vec<u16>>())
    }
}

pub(super) fn relation(bytes: TokenStream, units: TokenStream) -> TokenStream {
    quote!({
        let (__wc_bytes, __wc_units) = (#bytes, #units);
        ::std::str::from_utf8(__wc_bytes)
            .is_ok_and(|s| s.encode_utf16().eq(__wc_units.iter().copied()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_off_by_one_in_scalar_width() {
        let mut defs = windows_creusot::logic_definitions();
        let byte_encoding = defs
            .iter_mut()
            .find(|d| d.sig.ident == "byte_encoding")
            .unwrap();
        let Some(Term::If(branch)) = &mut byte_encoding.body else {
            panic!("expected UTF-8 width split")
        };
        *branch.cond = parse_quote!(scalar <= 0x80);
        assert!(
            validate(&defs)
                .unwrap_err()
                .to_string()
                .contains("byte_encoding")
        );
    }

    #[test]
    fn rejects_drift_in_each_dependency_before_emitting_the_intrinsic() {
        let mut defs = windows_creusot::logic_definitions();
        validate(&defs).unwrap();
        for name in ["transcodes", "wide_scalar", "byte_encoding"] {
            let i = defs.iter().position(|d| d.sig.ident == name).unwrap();
            let original = defs.remove(i);
            assert!(validate(&defs).is_err());
            defs.push(original.clone());
            defs.push(original.clone());
            assert!(validate(&defs).is_err());
            defs.pop();
            for mutate in [
                |d: &mut LogicDefinition| d.body = Some(parse_quote!(true)),
                |d: &mut LogicDefinition| d.attrs.push(parse_quote!(#[requires(false)])),
                |d: &mut LogicDefinition| d.sig.inputs.clear(),
                |d: &mut LogicDefinition| d.imports.clear(),
                |d: &mut LogicDefinition| d.path.clear(),
            ] {
                mutate(defs.last_mut().unwrap());
                assert!(validate(&defs).unwrap_err().to_string().contains(name));
                *defs.last_mut().unwrap() = original.clone();
            }
        }
    }
}
