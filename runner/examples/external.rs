//! Inventory every enabled Windows free function and generate strict downstream callers.
//! Run through scripts/check-external.py. This program never executes a Windows API.
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use serde::Serialize;
use syn::{FnArg, Pat};
use windows_creusot::Source;

#[derive(Serialize)]
struct Api {
    id: String,
    feature: &'static str,
    contract: &'static str,
    signature: String,
    requires: Vec<String>,
    ensures: Vec<String>,
}

fn clause(term: &impl ToTokens) -> String {
    term.to_token_stream().to_string().replace("== >", "==>")
}

fn callers(apis: &mut Vec<Api>, input: Source) -> TokenStream {
    let file = input.path;
    let mut calls = input.imports;
    for function in input.contracts {
        let path = function.path;
        let mut sig = function.sig;
        let name = sig.ident.clone();
        let id = quote!(#(#path::)*#name).to_string().replace(' ', "");
        let record = Api {
            id,
            feature: input.feature,
            contract: file,
            signature: sig.to_token_stream().to_string(),
            requires: function.requires.iter().map(clause).collect(),
            ensures: function.ensures.iter().map(clause).collect(),
        };
        let args = sig.inputs.iter().map(|arg| {
            let FnArg::Typed(arg) = arg else {
                panic!("{file}: unsupported receiver")
            };
            let Pat::Ident(arg) = arg.pat.as_ref() else {
                panic!("{file}: expected named argument")
            };
            &arg.ident
        });
        // Deliberately omit the declaration's attributes. Any pre/postconditions
        // in the translated call must come from the dependency's metadata.
        sig.ident = format_ident!("probe_{}", apis.len());
        calls.extend(quote!(pub #sig { unsafe { #(#path::)*#name(#(#args),*) } }));
        apis.push(record);
    }
    calls
}

fn main() {
    let mut apis = Vec::new();
    let mut source = quote! {
        #![deny(creusot::contractless_external_function)]
        #![allow(unused_imports, non_snake_case)]
        use creusot_std as _;
        use windows_creusot as _;
    };
    for (i, input) in windows_creusot::sources().into_iter().enumerate() {
        // Keep each declaration's type imports scoped as in the contracts crate.
        let module = format_ident!("source_{i}");
        let calls = callers(&mut apis, input);
        source.extend(quote!(pub mod #module { #calls }));
    }
    println!(
        "{}",
        serde_json::json!({"apis": apis, "source": source.to_string()})
    );
}
