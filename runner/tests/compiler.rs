#[path = "../codegen/mod.rs"]
mod codegen;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Block, Expr, File, ImplItem, Item, Stmt, Token, parse_quote, punctuated::Punctuated};

fn generated(declarations: TokenStream) -> File {
    let suite = codegen::compile(declarations).unwrap().suite;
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
    let captured = windows_creusot::sources()
        .into_iter()
        .map(|s| s.tokens)
        .collect();
    let result = codegen::compile(captured).unwrap();
    let file: File = syn::parse2(result.suite).unwrap();
    let inventory: serde_json::Value =
        serde_json::from_str(include_str!("../../metadata/contracts.json")).unwrap();
    let ids = inventory["apis"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap());
    assert!(result.contracts.iter().map(|d| d.id.as_str()).eq(ids));
    let automation = syn::parse2::<File>(result.automation).unwrap();
    let conversions = result
        .contracts
        .iter()
        .filter(|d| d.backend == Some("automation"));
    assert_eq!(automation.items.len(), conversions.clone().count());
    for d in conversions {
        let expected = format!("check_{}", d.id.rsplit("::").next().unwrap());
        assert_eq!(
            automation
                .items
                .iter()
                .filter(|i| matches!(i, Item::Fn(f) if f.sig.ident == expected))
                .count(),
            1
        );
    }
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
    let mut names = vec![];
    for item in &file.items {
        let Item::Impl(implementation) = item else {
            continue;
        };
        let ty = &implementation.self_ty;
        let expected: Expr = parse_quote!(crate::runtime::descriptor::<#ty>());
        assert_eq!(entries.iter().filter(|e| **e == expected).count(), 1);
        for member in &implementation.items {
            if let ImplItem::Const(c) = member
                && c.ident == "NAME"
            {
                let Expr::Lit(literal) = &c.expr else {
                    panic!("missing qualified name")
                };
                let syn::Lit::Str(name) = &literal.lit else {
                    panic!("expected name string")
                };
                names.push(name.value());
            }
        }
    }
    names.sort();
    assert!(
        names
            .iter()
            .map(String::as_str)
            .eq(apis.iter().map(|row| row["id"].as_str().unwrap()))
    );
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
        (conversion(quote!(#[requires(cp@ > 0)])), "no ensures"),
        (
            conversion(quote!(#[unrecognized(true)] #[ensures(true)])),
            "unsupported contract attribute",
        ),
        (
            conversion(quote!(#[ensures(result@ >)])),
            "MultiByteToWideChar",
        ),
    ] {
        let err = codegen::compile(tokens).unwrap_err();
        assert!(err.to_string().contains(diagnostic), "{err}");
    }
}

fn rejected(tokens: TokenStream) -> String {
    let result = codegen::compile(tokens).unwrap();
    assert!(result.automation.is_empty());
    assert!(!result.suite.to_string().contains("invoke"));
    assert_eq!(result.contracts.len(), 1);
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "verification-only");
    assert_eq!(decision.backend, None);
    assert!(decision.checked_ensures.is_empty());
    assert!(!decision.reasons.is_empty());
    decision.reasons[0].detail.clone()
}

#[test]
fn no_invocation_without_reviewed_inputs_every_precondition_and_a_check() {
    let one = conversion(quote!(#[ensures(result@ >= 0)]));
    for (tokens, diagnostic) in [
        (quote!(mod nested { #one }), "unreviewed Win32 call"),
        (
            conversion(
                quote!(#[requires(cp@ > 0)] #[requires(forall<i: Int> i == i)] #[ensures(true)]),
            ),
            "unsupported Pearlite",
        ),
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
        let err = rejected(tokens);
        assert!(err.contains(diagnostic), "{err}");
    }
}

#[test]
fn partial_monitors_keep_the_original_indices_and_complete_preconditions() {
    let tokens = conversion(quote!(
        #[requires(cp@ == 65001)]
        #[ensures(result@ >= 0)]
        #[ensures(cp@ == 65001 ==> forall<i: Int> i == i)]
        #[ensures(result@ <= 12)]
    ));
    let result = codegen::compile(tokens).unwrap();
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "partial");
    assert_eq!(decision.backend, Some("wincheck"));
    assert_eq!(decision.checked_ensures, [1, 3]);
    assert_eq!(decision.reasons.len(), 1);
    assert_eq!(decision.reasons[0].clause.as_deref(), Some("ensures[2]"));
    assert_eq!(decision.reasons[0].code, "unsupported-ensures");
    assert!(!result.suite.to_string().contains("forall"));
    let file = syn::parse2(result.suite).unwrap();
    assert_eq!(vector_elements(method(&file, "requires")).len(), 1);
    let post = vector_elements(method(&file, "ensures"));
    assert_eq!(post.len(), 2);
    assert_eq!(
        post[1],
        parse_quote!(Some((i128::from(result)) <= (12i128)))
    );
}

#[test]
fn mixed_catalogs_use_full_paths_and_projections() {
    let known = conversion(quote!(#[ensures(result@ >= 0)]));
    let unknown = globalization(quote! {
        #[ensures(result@ >= 0)] unsafe fn Unknown(x: u32) -> i32;
        #[ensures(true)] unsafe fn Other<T>(x: Option<*mut T>) -> WinResult<i32>;
    });
    let result = codegen::compile(quote!(#unknown #known)).unwrap();
    let ds = &result.contracts;
    assert_eq!(ds.len(), 3);
    assert_eq!(ds[0].status, "executable");
    assert!(ds[0].reasons.is_empty());
    assert_eq!(
        ds[1].reasons.iter().map(|r| r.code).collect::<Vec<_>>(),
        ["generic-binding", "raw-pointer", "unsupported-result"]
    );
    assert_eq!(ds[2].reasons[0].code, "unreviewed-call");
    assert!(!result.suite.to_string().contains("Unknown"));
    assert!(!result.suite.to_string().contains("Other"));
}

#[test]
fn automation_checks_follow_the_success_branch_and_reject_unreviewed_calls() {
    let compile = |tokens| codegen::compile(tokens).map(|result| result.automation);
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
    let strict = compile(example(
        quote!(match result { Ok(y) => y@ == x@, Err(_) => x@ < i16::MIN@ || x@ > i16::MAX@ }),
    ))
    .unwrap();
    assert_ne!(strict.to_string(), eq.to_string());
    assert!(strict.to_string().contains("32767"));
    assert!(
        !compile(example(
            quote!(match result { Ok(y) => y@ == x@, Err(_) => false })
        ))
        .unwrap()
        .is_empty()
    );
    for bad in [
        quote!(match result { Ok(y) => y@ == x@, Err(_) => y@ == 0 }),
        quote!(match result { Ok(y) => x@ == x@, Err(_) => true }),
        quote!(match result { Ok(y) => y@ == z@, Err(_) => true }),
    ] {
        rejected(example(bad));
    }
    rejected(quote!(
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
    ));
    let guarded = quote! {
        mod windows { mod Win32 { mod System { mod Ole {
            #[requires(x@ >= 0)]
            #[ensures(match result { Ok(y) => y@ == x@, Err(_) => true })]
            unsafe fn VarI2FromI4(x:i32) -> WinResult<i16>;
        } } } }
    };
    assert!(rejected(guarded).contains("full integer domain"));
}

#[test]
fn an_unreviewed_namesake_cannot_change_a_native_symbol_or_create_a_call() {
    let known = conversion(quote!(#[ensures(result@ >= 0)]));
    let native = codegen::compile(known.clone()).unwrap();
    let both = codegen::compile(quote!(mod Other { #known } #known)).unwrap();
    assert_eq!(native.suite.to_string(), both.suite.to_string());
    assert_eq!(both.contracts.len(), 2);
    assert_eq!(
        both.contracts
            .iter()
            .filter(|d| d.backend.is_some())
            .count(),
        1
    );
}
