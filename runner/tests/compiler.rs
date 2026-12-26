#[path = "../codegen/mod.rs"]
mod codegen;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Block, Expr, File, ImplItem, Item, Stmt, Token, parse_quote, punctuated::Punctuated};
use windows_creusot::{Contract, LogicDefinition};

fn generated(contract: Contract) -> File {
    let suite = codegen::compile(vec![contract], &[]).unwrap().suite;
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
        .flat_map(|s| s.contracts)
        .collect();
    let result = codegen::compile(captured, &windows_creusot::logic_definitions()).unwrap();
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

fn contract(path: syn::Path, item: syn::ForeignItemFn) -> syn::Result<Contract> {
    let path = path
        .segments
        .into_iter()
        .map(|segment| segment.ident)
        .collect();
    Contract::from_item(path, item)
}

fn globalization(item: syn::ForeignItemFn) -> Contract {
    contract(parse_quote!(windows::Win32::Globalization), item).unwrap()
}

fn ole(item: syn::ForeignItemFn) -> Contract {
    contract(parse_quote!(windows::Win32::System::Ole), item).unwrap()
}

// Use renamed parameters to catch accidental dependence on spec-local names.
fn conversion_item(attributes: TokenStream) -> syn::ForeignItemFn {
    parse_quote! {
        #attributes
        unsafe fn MultiByteToWideChar(
            cp: u32, mode: MULTI_BYTE_TO_WIDE_CHAR_FLAGS, bytes: &[u8], out: Option<&mut [u16]>
        ) -> i32;
    }
}

fn conversion(attributes: TokenStream) -> Contract {
    globalization(conversion_item(attributes))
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
    let one = || conversion(quote!(#[ensures(result@ >= 0)]));
    for (contracts, diagnostic) in [
        (vec![], "no external contracts"),
        (vec![one(), one()], "duplicate contract name"),
    ] {
        let err = codegen::compile(contracts, &[]).unwrap_err();
        assert!(err.to_string().contains(diagnostic), "{err}");
    }
    for (attributes, diagnostic) in [
        (quote!(#[requires(cp@ > 0)]), "no ensures"),
        (
            quote!(#[unrecognized(true)] #[ensures(true)]),
            "unsupported contract attribute",
        ),
        (quote!(#[ensures(result@ >)]), "MultiByteToWideChar"),
    ] {
        let Err(err) = contract(
            parse_quote!(windows::Win32::Globalization),
            conversion_item(attributes),
        ) else {
            panic!("accepted invalid contract");
        };
        assert!(err.to_string().contains(diagnostic), "{err}");
    }
}

fn rejected(contract: Contract) -> String {
    let result = codegen::compile(vec![contract], &[]).unwrap();
    blocked(&result);
    result.contracts[0].reasons[0].detail.clone()
}

fn blocked(result: &codegen::Generated) {
    assert!(result.automation.is_empty());
    assert!(!result.suite.to_string().contains("invoke"));
    assert_eq!(result.contracts.len(), 1);
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "verification-only");
    assert_eq!(decision.backend, None);
    assert!(decision.checked_ensures.is_empty());
    assert!(!decision.reasons.is_empty());
}

#[test]
fn no_invocation_without_reviewed_inputs_every_precondition_and_a_check() {
    let mut nested = conversion(quote!(#[ensures(result@ >= 0)]));
    nested.path.insert(0, parse_quote!(nested));
    for (contract, diagnostic) in [
        (nested, "unreviewed Win32 call"),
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
            globalization(parse_quote!(
                #[ensures(true)]
                unsafe fn Unknown(x: u32) -> i32;
            )),
            "unreviewed Win32 call",
        ),
        (
            globalization(parse_quote!(
                #[ensures(true)]
                unsafe fn MultiByteToWideChar(x: u32) -> i32;
            )),
            "unreviewed Win32 call",
        ),
    ] {
        let err = rejected(contract);
        assert!(err.contains(diagnostic), "{err}");
    }
}

#[test]
fn partial_monitors_keep_the_original_indices_and_complete_preconditions() {
    let contract = conversion(quote!(
        #[requires(cp@ == 65001)]
        #[ensures(result@ >= 0)]
        #[ensures(cp@ == 65001 ==> forall<i: Int> i == i)]
        #[ensures(result@ <= 12)]
    ));
    let result = codegen::compile(vec![contract], &[]).unwrap();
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
    let unknown = globalization(parse_quote! {
        #[ensures(result@ >= 0)] unsafe fn Unknown(x: u32) -> i32;
    });
    let generic = globalization(parse_quote! {
        #[ensures(true)] unsafe fn Other<T>(x: Option<*mut T>) -> WinResult<i32>;
    });
    let result = codegen::compile(vec![unknown, generic, known], &[]).unwrap();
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
    let compile = |contract| codegen::compile(vec![contract], &[]).map(|result| result.automation);
    let example = |body: TokenStream| {
        ole(parse_quote! {
            #[ensures(#body)] unsafe fn VarI2FromI4(x:i32) -> WinResult<i16>;
        })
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
    rejected(ole(parse_quote! {
        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => true })]
        unsafe fn VarI2FromI4(x: u64) -> WinResult<i16>;
    }));
    let guarded = ole(parse_quote! {
        #[requires(x@ >= 0)]
        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => true })]
        unsafe fn VarI2FromI4(x:i32) -> WinResult<i16>;
    });
    assert!(rejected(guarded).contains("full integer domain"));
}

#[test]
fn an_unreviewed_namesake_cannot_change_a_native_symbol_or_create_a_call() {
    let known = || conversion(quote!(#[ensures(result@ >= 0)]));
    let native = codegen::compile(vec![known()], &[]).unwrap();
    let mut other = known();
    other.path.insert(0, parse_quote!(Other));
    let both = codegen::compile(vec![other, known()], &[]).unwrap();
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

fn compiled_with_logic(attributes: TokenStream, logic: &[LogicDefinition]) -> File {
    let result = codegen::compile(vec![conversion(attributes)], logic).unwrap();
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "executable", "{:?}", decision.reasons);
    syn::parse2(result.suite).unwrap()
}

#[test]
fn changing_a_captured_callee_changes_the_generated_check_only() {
    // The contract calls terminated_output, whose Some arm calls terminated.
    // Mutate only the leaf, leaving the contract and both names unchanged.
    let mut logic = windows_creusot::logic_definitions();
    let attrs = quote!(#[ensures(crate::models::wide::terminated_output(out, result@))]);
    let original = compiled_with_logic(attrs.clone(), &logic);
    let leaf = logic
        .iter_mut()
        .find(|f| f.path.last().is_some_and(|id| id == "wide") && f.sig.ident == "terminated")
        .unwrap();
    leaf.body = Some(parse_quote!(count > 37));
    let changed = compiled_with_logic(attrs, &logic);
    for name in ["strategy", "requires", "invoke"] {
        assert_eq!(method(&original, name), method(&changed, name));
    }
    assert_ne!(method(&original, "ensures"), method(&changed, "ensures"));
}

fn scalar_helpers() -> [LogicDefinition; 2] {
    let mut inner = windows_creusot::logic_definitions()
        .into_iter()
        .find(|f| f.path.last().is_some_and(|id| id == "wide") && f.sig.ident == "terminated")
        .unwrap();
    inner.attrs = vec![parse_quote!(#[logic(open)])];
    // This parameter shadows the API's cp. Only the supplied argument is in scope.
    inner.sig = parse_quote!(fn inner(cp: Int) -> bool);
    inner.body = Some(parse_quote!(cp >= 1200));
    let mut outer = inner.clone();
    outer.sig = parse_quote!(fn outer(value: Int) -> bool);
    outer.body = Some(parse_quote!(inner(value)));
    [inner, outer]
}

#[test]
fn nested_helpers_bind_arguments_in_their_own_scope() {
    let mut helpers = scalar_helpers();
    let checks = |argument: TokenStream, helpers: &[LogicDefinition]| {
        compiled_with_logic(
            quote! {
                #[requires(crate::models::wide::outer(#argument))]
                #[ensures(crate::models::wide::outer(result@))]
            },
            helpers,
        )
    };
    let cp = checks(quote!(cp@), &helpers);
    let mode = checks(quote!(mode.0@), &helpers);
    assert_ne!(method(&cp, "requires"), method(&mode, "requires"));
    assert_eq!(method(&cp, "ensures"), method(&mode, "ensures"));

    helpers[0].body = Some(parse_quote!(cp < 1200));
    let changed = checks(quote!(mode.0@), &helpers);
    for name in ["requires", "ensures"] {
        assert_ne!(method(&mode, name), method(&changed, name));
    }
}

#[test]
fn invalid_nested_logic_cannot_authorize_a_native_call() {
    let mut helpers = scalar_helpers();
    for invalid in [
        parse_quote!(missing(cp)),
        parse_quote!(crate::models::other::inner(cp)),
        parse_quote!(outer(cp)),    // indirect recursion
        parse_quote!(value > 0),    // caller-local binding
        parse_quote!(mode.0@ == 0), // API-local binding
    ] {
        helpers[0].body = Some(invalid);
        let contract = conversion(quote! {
            #[requires(crate::models::wide::outer(cp@))]
            #[ensures(result@ >= 0)]
        });
        let result = codegen::compile(vec![contract], &helpers).unwrap();
        blocked(&result);
        assert_eq!(result.contracts[0].reasons[0].code, "unsupported-requires");
    }
}

#[test]
fn ensures_binders_are_local_and_triggers_do_not_change_checks() {
    let contract = conversion(quote! {
        #[ensures(result@ > 0)]
        #[ensures(#[trigger(bytes@.len())] result@ > 0)]
        #[ensures(|written| written@ > 0)]
        #[ensures(|written| #[trigger(bytes@.len())] written@ > 0)]
        #[ensures(#[trigger(bytes@.len())] |written| written@ > 0)]
        #[ensures(written@ > 0)]
        #[ensures(|cp| cp@ > 0)]
    });
    let result = codegen::compile(vec![contract], &[]).unwrap();
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "partial");
    assert_eq!(
        decision.checked_ensures,
        [1, 2, 3, 4, 5],
        "{:?}",
        decision.reasons
    );
    let suite = syn::parse2(result.suite).unwrap();
    let checks = vector_elements(method(&suite, "ensures"));
    assert_eq!(checks[0], checks[1]);
    assert_eq!(checks[2], checks[3]);
    assert_eq!(checks[2], checks[4]);
    let alias = &checks[2];
    assert!(quote!(#alias).to_string().contains("result"));
}

#[test]
fn scalar_lemma_compilation_uses_its_actual_assumptions_and_conclusion() {
    let mut defs = windows_creusot::logic_definitions();
    let compile = |defs: &[LogicDefinition]| {
        let suite = codegen::compile(vec![conversion(quote!(#[ensures(true)]))], defs)
            .unwrap()
            .suite;
        let file: File = syn::parse2(suite).unwrap();
        let boundaries = file
            .items
            .iter()
            .find_map(|item| match item {
                Item::Fn(f)
                    if f.sig.ident == "property_crate_models_resource_rebase_boundaries" =>
                {
                    Some(quote!(#f).to_string())
                }
                _ => None,
            })
            .expect("missing generated boundary cases");
        let random = file
            .items
            .into_iter()
            .find_map(|item| match item {
                Item::Macro(m)
                    if m.mac
                        .tokens
                        .to_string()
                        .contains("property_crate_models_resource_rebase") =>
                {
                    Some(m.mac.tokens.to_string())
                }
                _ => None,
            })
            .expect("missing generated rebase property");
        (random, boundaries)
    };
    let (original, boundaries) = compile(&defs);
    assert!(original.contains("prop_assume"));
    assert!(original.contains("prop_assert"));
    let lemma = defs.iter_mut().find(|f| f.sig.ident == "rebase").unwrap();
    let conclusion = lemma
        .attrs
        .iter_mut()
        .find(|a| a.path().is_ident("ensures"))
        .unwrap();
    *conclusion = parse_quote!(#[ensures(within(capacity, base + offset, count + 1))]);
    let (changed, changed_boundaries) = compile(&defs);
    assert_ne!(boundaries, changed_boundaries);
    assert!(changed_boundaries.contains("count + 1"));
    assert_ne!(original, changed);
    assert_eq!(
        original.split_once("prop_assert").unwrap().0,
        changed.split_once("prop_assert").unwrap().0
    );
}

#[test]
fn drift_in_the_transcoding_relation_disables_only_dependent_guarantees() {
    let mut defs = windows_creusot::logic_definitions();
    let transcodes = defs
        .iter_mut()
        .find(|f| f.sig.ident == "transcodes")
        .unwrap();
    transcodes.body = Some(parse_quote!(true));
    let contract = conversion(quote! {
        #[ensures(result@ >= 0)]
        #[ensures(crate::models::utf8::strict_count(bytes, out, result@))]
        #[ensures(result@ > 0 ==> crate::models::utf8::strict_write(bytes, out, result@))]
    });
    let result = codegen::compile(vec![contract], &defs).unwrap();
    let decision = &result.contracts[0];
    assert_eq!(decision.status, "partial");
    assert_eq!(decision.checked_ensures, [1]);
    assert_eq!(decision.reasons.len(), 2);
    assert!(
        decision
            .reasons
            .iter()
            .all(|r| r.detail.contains("transcodes"))
    );
    assert!(!result.suite.to_string().contains("from_utf8"));
}
