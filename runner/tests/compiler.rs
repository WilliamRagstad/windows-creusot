#[path = "../codegen/mod.rs"]
mod codegen;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Block, Expr, File, ImplItem, Item, Stmt, Token, parse_quote, punctuated::Punctuated};

fn generated(declarations: TokenStream) -> File {
    let suite = codegen::compile(declarations).unwrap();
    syn::parse_file(&suite.to_string()).expect("generated invalid Rust")
}

fn last_expression(block: &Block) -> &Expr {
    let Some(Stmt::Expr(expr, None)) = block.stmts.last() else {
        panic!("missing return expression")
    };
    expr
}

fn vector_elements(block: &Block) -> Punctuated<Expr, Token![,]> {
    let Expr::Macro(expr) = last_expression(block) else {
        panic!("expected a generated vector")
    };
    assert!(expr.mac.path.is_ident("vec"));
    expr.mac
        .parse_body_with(Punctuated::parse_terminated)
        .unwrap()
}

#[test]
fn native_extern_spec_registers_each_contract_once() {
    let file = generated(windows_creusot::declarations());
    let suite = file
        .items
        .iter()
        .find_map(|item| match item {
            Item::Fn(f) if f.sig.ident == "suite" => Some(&f.block),
            _ => None,
        })
        .unwrap();
    let entries = vector_elements(suite);
    let inventory: serde_json::Value =
        serde_json::from_str(include_str!("../../metadata/bindings.json")).unwrap();
    let apis = inventory["apis"].as_array().unwrap();
    assert_eq!(entries.len(), apis.len());
    for row in apis {
        let path = row["id"].as_str().unwrap();
        let api: syn::Ident = syn::parse_str(path.rsplit("::").next().unwrap()).unwrap();
        let expected: Expr = parse_quote!(crate::runtime::descriptor::<#api>());
        assert_eq!(entries.iter().filter(|e| **e == expected).count(), 1);
    }
}

fn globalization(body: TokenStream) -> TokenStream {
    quote! { mod windows { mod Win32 { mod Globalization { #body } } } }
}

// Use renamed parameters to catch accidental dependence on spec-local names.
fn conversion(attributes: TokenStream) -> TokenStream {
    globalization(quote! {
        #attributes
        unsafe fn MultiByteToWideChar(
            cp: u32, mode: MULTI_BYTE_TO_WIDE_CHAR_FLAGS, bytes: &[u8], out: Option<&mut [u16]>
        ) -> i32;
    })
}

fn method<'a>(file: &'a File, name: &str) -> &'a Block {
    file.items
        .iter()
        .find_map(|item| {
            let Item::Impl(i) = item else { return None };
            i.items.iter().find_map(|method| match method {
                ImplItem::Fn(f) if f.sig.ident == name => Some(&f.block),
                _ => None,
            })
        })
        .unwrap()
}

#[test]
fn changing_requires_changes_both_strategies_and_runtime_filters() {
    for (page, min) in [(65001u32, 1usize), (1252, 17)] {
        let literal = proc_macro2::Literal::u32_unsuffixed(page);
        let threshold = proc_macro2::Literal::usize_unsuffixed(min - 1);
        let file = generated(conversion(quote! {
            #[requires(cp@ == #literal)]
            #[requires(bytes@.len() > #threshold)]
            #[requires(bytes@.len() <= 40)]
            #[ensures(result@ >= 0)]
        }));
        let mut expr = last_expression(method(&file, "strategy"));
        while let Expr::MethodCall(call) = expr {
            expr = &call.receiver;
        }
        let Expr::Tuple(generators) = expr else {
            panic!("expected argument strategies")
        };
        assert_eq!(generators.elems[0], parse_quote!(Just(#page)));
        assert_eq!(
            generators.elems[2],
            parse_quote!(crate::strategies::bytes(#min, 40usize))
        );

        let checks = vector_elements(method(&file, "requires"));
        let value = i128::from(page);
        let lower = (min - 1) as i128;
        assert_eq!(checks[0], parse_quote!((i128::from(cp)) == (#value)));
        assert_eq!(checks[1], parse_quote!((bytes.len() as i128) > (#lower)));
    }
}

#[test]
fn postconditions_never_narrow_the_generated_inputs() {
    let original = generated(conversion(quote!(#[ensures(result@ >= 0)])));
    let changed = generated(conversion(quote! {
        #[ensures(cp@ == 1252)]
        #[ensures(result@ > 0 ==> result@ <= bytes@.len())]
    }));
    for name in ["strategy", "requires"] {
        assert_eq!(method(&original, name), method(&changed, name));
    }
    let checks = vector_elements(method(&changed, "ensures"));
    assert_eq!(checks.len(), 2);
    assert_eq!(
        checks[0],
        parse_quote!(Some((i128::from(cp)) == (1252i128)))
    );
    assert_eq!(
        checks[1],
        parse_quote!(if (i128::from(result)) > (0i128) {
            Some((i128::from(result)) <= (bytes.len() as i128))
        } else {
            None
        })
    );
}

#[test]
fn invalid_contracts_fail_at_generation() {
    let one = conversion(quote!(#[ensures(result@ >= 0)]));
    for (tokens, diagnostic) in [
        (quote!(), "no external contracts"),
        (quote!(#one #one), "duplicate contract name"),
        (quote!(mod nested { #one }), "unreviewed Win32 call"),
        (conversion(quote!(#[requires(cp@ > 0)])), "no ensures"),
        (
            conversion(quote!(#[ensures(forall<i: Int> i == i)])),
            "unsupported Pearlite",
        ),
        (
            conversion(quote!(#[requires(result@ == 0)] #[ensures(true)])),
            "only in scope in ensures",
        ),
        (
            conversion(quote!(#[requires(cp@ < 0)] #[ensures(true)])),
            "no feasible values",
        ),
        (
            conversion(quote!(#[unrecognized(true)] #[ensures(true)])),
            "unsupported contract attribute",
        ),
        (
            globalization(quote!(
                #[ensures(true)]
                unsafe fn Unknown(x: u32) -> i32;
            )),
            "unreviewed Win32 call",
        ),
        (
            globalization(quote!(
                #[ensures(true)]
                unsafe fn MultiByteToWideChar(x: u32) -> i32;
            )),
            "unreviewed Win32 call",
        ),
    ] {
        let err = codegen::compile(tokens).unwrap_err();
        assert!(err.to_string().contains(diagnostic), "{err}");
    }
}

#[cfg(feature = "automation-tests")]
#[test]
fn automation_checks_follow_the_success_branch_and_reject_unreviewed_calls() {
    use codegen::automation::compile;
    let suite = compile(windows_creusot::automation_declarations()).unwrap();
    assert_eq!(syn::parse2::<File>(suite).unwrap().items.len(), 34);
    let example = |body: TokenStream| {
        quote! { mod windows { mod Win32 { mod System { mod Ole {
            #[ensures(#body)] unsafe fn VarI2FromI4(x:i32) -> WinResult<i16>;
        } } } } }
    };
    let eq = compile(example(
        quote!(match result { Ok(y) => y@ == x@, Err(_) => true }),
    ))
    .unwrap();
    let ne = compile(example(
        quote!(match result { Ok(y) => y@ != x@, Err(_) => true }),
    ))
    .unwrap();
    assert_ne!(eq.to_string(), ne.to_string());
    for bad in [
        quote!(match result { Ok(y) => y@ == x@, Err(_) => false }),
        quote!(match result { Ok(y) => x@ == x@, Err(_) => true }),
        quote!(match result { Ok(y) => y@ == z@, Err(_) => true }),
    ] {
        assert!(compile(example(bad)).is_err());
    }
    assert!(
        compile(quote!(
            mod windows {
                mod Win32 {
                    mod System {
                        mod Ole {
                            #[ensures(match result { Ok(y) => y@ == x@, Err(_) => true })]
                            unsafe fn VarI2FromI4(x: u64) -> WinResult<i16>;
                        }
                    }
                }
            }
        ))
        .is_err()
    );
}
