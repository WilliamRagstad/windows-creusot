//! Inventory the additional declarations and generate strict downstream callers.
//! Run through scripts/check-external.py. This program never executes a Windows API.
use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, format_ident, quote};
use serde::Serialize;
use std::{env, fs, path::Path};
use syn::{
    FnArg, ForeignItemFn, Item, LitStr, Pat, Token, braced,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

struct Block {
    namespace: Vec<Ident>,
    functions: Vec<ForeignItemFn>,
}

impl Parse for Block {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        input.parse::<Token![mod]>()?;
        let path = Punctuated::<Ident, Token![.]>::parse_separated_nonempty(input)?;
        let body;
        braced!(body in input);
        let mut functions = Vec::new();
        while !body.is_empty() {
            functions.push(body.parse()?);
        }
        Ok(Self {
            namespace: path.into_iter().collect(),
            functions,
        })
    }
}

#[derive(Serialize)]
struct Api {
    id: String,
    feature: String,
    contract: String,
    signature: String,
    requires: Vec<String>,
    ensures: Vec<String>,
}

fn read_file(path: &str) -> Vec<Item> {
    let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    syn::parse_file(&source)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .items
}

fn declarations(apis: &mut Vec<Api>, file: &str, feature: &str) -> TokenStream {
    let mut calls = TokenStream::new();
    for item in read_file(file) {
        let Item::Macro(mac) = item else {
            panic!("{file}: expected win32_spec!")
        };
        assert!(
            mac.mac.path.is_ident("win32_spec"),
            "{file}: unexpected macro"
        );
        let block = mac
            .mac
            .parse_body::<Block>()
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        let path = &block.namespace;
        for function in block.functions {
            let mut sig = function.sig;
            let name = sig.ident.clone();
            let id = quote!(#(#path::)*#name).to_string().replace(' ', "");
            let mut record = Api {
                id,
                feature: feature.into(),
                contract: file.into(),
                signature: sig.to_token_stream().to_string(),
                requires: Vec::new(),
                ensures: Vec::new(),
            };
            for attr in function.attrs {
                let clauses = if attr.path().is_ident("requires") {
                    &mut record.requires
                } else if attr.path().is_ident("ensures") {
                    &mut record.ensures
                } else if attr.path().is_ident("doc") {
                    continue;
                } else {
                    panic!("{file}: unexpected attribute on {name}");
                };
                attr.parse_args::<pearlite_syn::Term>()
                    .unwrap_or_else(|e| panic!("{file}: {name}: {e}"));
                clauses.push(attr.meta.require_list().unwrap().tokens.to_string());
            }
            assert!(!record.ensures.is_empty(), "{file}: no ensures on {name}");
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
    }
    assert!(!calls.is_empty(), "{file}: no declarations");
    calls
}

fn main() {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
    let mut apis = Vec::new();
    let mut source = quote! {
        #![deny(creusot::contractless_external_function)]
        #![allow(unused_imports, non_snake_case)]
        use creusot_std as _;
        use windows_creusot as _;
    };
    for item in read_file("specs/src/external/mod.rs") {
        let Item::Mod(module) = item else {
            panic!("expected an inline domain module")
        };
        let domain = module.ident;
        let mut feature = None;
        for attr in module.attrs.iter().filter(|a| a.path().is_ident("cfg")) {
            attr.parse_nested_meta(|meta| {
                if !meta.path.is_ident("feature") || feature.is_some() {
                    return Err(meta.error("expected a single domain feature"));
                }
                feature = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            })
            .unwrap();
        }
        let feature = feature.expect("missing domain feature");
        let mut body = TokenStream::new();
        for element in module.content.unwrap().1 {
            match element {
                Item::Use(import) => import.to_tokens(&mut body),
                Item::Macro(mac) if mac.mac.path.is_ident("include") => {
                    let file = mac.mac.parse_body::<LitStr>().unwrap().value();
                    let path = format!("specs/src/external/{file}");
                    body.extend(declarations(&mut apis, &path, &feature));
                }
                _ => panic!("unexpected domain item in {domain}"),
            }
        }
        source.extend(quote!(pub mod #domain { #body }));
    }
    // The independently audited native inventory supplies this file list.
    let mut native = TokenStream::new();
    for file in env::args().skip(1) {
        native.extend(declarations(&mut apis, &file, "all-contracts"));
    }
    source.extend(quote! {
        pub mod native {
            use windows::core::NTSTATUS;
            use windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS;
            #native
        }
    });
    println!(
        "{}",
        serde_json::json!({"apis": apis, "source": source.to_string()})
    );
}
