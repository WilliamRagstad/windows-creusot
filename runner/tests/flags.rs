#[path = "../codegen/flags.rs"]
mod flags;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, File, Item, Path, Stmt, parse_quote};
use windows_creusot::FlagDeclaration;

fn fixture(ty: Path, contains: TokenStream) -> Vec<FlagDeclaration> {
    [
        (
            None,
            parse_quote! {
                #contains
                fn contains(&self, other: Self) -> bool;
            },
        ),
        (
            Some(parse_quote!(core::ops::BitOr)),
            parse_quote! {
                #[ensures(result.0 == (self.0 | other.0))]
                fn bitor(self, other: Self) -> Self;
            },
        ),
        (
            Some(parse_quote!(core::ops::BitAnd)),
            parse_quote! {
                #[ensures(result.0 == (self.0 & other.0))]
                fn bitand(self, other: Self) -> Self;
            },
        ),
        (
            Some(parse_quote!(core::ops::Not)),
            parse_quote! {
                #[ensures(result.0 == !self.0)]
                fn not(self) -> Self;
            },
        ),
        (
            Some(parse_quote!(core::ops::BitOrAssign)),
            parse_quote! {
                #[ensures((^self).0 == (self.0 | other.0))]
                fn bitor_assign(&mut self, other: Self);
            },
        ),
        (
            Some(parse_quote!(core::ops::BitAndAssign)),
            parse_quote! {
                #[ensures((^self).0 == (self.0 & other.0))]
                fn bitand_assign(&mut self, other: Self);
            },
        ),
    ]
    .into_iter()
    .map(|(trait_path, method)| FlagDeclaration {
        ty: ty.clone(),
        trait_path,
        method,
    })
    .collect()
}

fn one(attrs: TokenStream) -> Vec<FlagDeclaration> {
    fixture(parse_quote!(windows::Win32::Foundation::FLAG), attrs)
}

fn generated(input: Vec<FlagDeclaration>) -> File {
    syn::parse2(flags::compile(input).unwrap()).unwrap()
}

fn checks(item: &Item) -> Vec<Expr> {
    let Item::Fn(f) = item else { panic!() };
    assert!(f.attrs[0].path().is_ident("test"));
    let Some(Stmt::Expr(Expr::Call(driver), _)) = f.block.stmts.last() else {
        panic!()
    };
    assert_eq!(*driver.func, parse_quote!(crate::flag_cases));
    let Expr::Closure(callback) = &driver.args[1] else {
        panic!()
    };
    let Expr::Block(body) = &*callback.body else {
        panic!()
    };
    assert_eq!(
        body.block.stmts[0],
        parse_quote!(let before = F(seed_a as _);)
    );
    assert_eq!(
        body.block.stmts[1],
        parse_quote!(let other = F(seed_b as _);)
    );
    body.block
        .stmts
        .iter()
        .filter_map(|s| {
            let Stmt::Expr(Expr::Block(check), _) = s else {
                return None;
            };
            let Some(Stmt::Macro(assertion)) = check.block.stmts.last() else {
                panic!()
            };
            assert_eq!(assertion.mac.path, parse_quote!(proptest::prop_assert));
            let args = assertion
                .mac
                .parse_body_with(
                    syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated,
                )
                .unwrap();
            Some(args[0].clone())
        })
        .collect()
}

#[test]
fn contracts_determine_the_checks_and_distinguish_initial_and_final_state() {
    let original = generated(one(
        quote!(#[ensures(result == ((self.0 & other.0) == other.0))]),
    ));
    let changed = generated(one(quote!(#[ensures(result == (self.0 == other.0))])));
    let mut before = checks(&original.items[0]);
    let after = checks(&changed.items[0]);
    assert_eq!(before.len(), 6);
    let pos = before
        .iter()
        .position(|e| *e == parse_quote!((result) == (((before.0) & (other.0)) == (other.0))))
        .unwrap();
    before[pos] = parse_quote!((result) == ((before.0) == (other.0)));
    assert_eq!(before, after);
    assert!(after.contains(&parse_quote!((after.0) == ((before.0) | (other.0)))));
    assert!(after.contains(&parse_quote!((after.0) == ((before.0) & (other.0)))));
    assert!(after.contains(&parse_quote!((result.0) == (!(before.0)))));
}

#[test]
fn separate_namespaces_do_not_collapse_same_named_types() {
    let attrs = quote!(#[ensures(result == (self.0 == other.0))]);
    let first = one(attrs.clone());
    let second = fixture(parse_quote!(windows::Win32::Storage::FLAG), attrs.clone());
    let winrt = fixture(parse_quote!(windows::Storage::FLAG), attrs.clone());
    let wdk = fixture(parse_quote!(windows::Wdk::Storage::FLAG), attrs);
    let file = generated([first.clone(), second, winrt, wdk].concat());
    assert_eq!(file.items.len(), 4);
    for item in &file.items {
        assert_eq!(checks(item).len(), 6);
    }
    assert!(flags::compile([first.clone(), first].concat()).is_err());
}

#[test]
fn unsupported_clauses_and_out_of_scope_projections_fail_closed() {
    for attrs in [
        quote!(),
        quote!(#[requires(result)]),
        quote!(#[ensures(|ret| ret == (self.0 == other.0))]),
        quote!(#[ensures(result)] #[ensures(result)]),
        quote!(#[ensures(result == self.0)]),
        quote!(#[ensures(result.0 == self.0)]),
        quote!(#[ensures(result == (self.1 == other.1))]),
        quote!(#[ensures(result == ((^self).0 == other.0))]),
        quote!(#[ensures(result == (self.0 + other.0 == other.0))]),
        quote!(#[ensures(result == arbitrary(self))]),
        quote!(#[ensures(result == (foreign.0 == other.0))]),
        quote!(#[ensures(self.0 == other.0)]),
    ] {
        assert!(flags::compile(one(attrs.clone())).is_err(), "{attrs}");
    }
}

#[test]
fn incomplete_or_unreviewed_external_declarations_are_rejected() {
    let attrs = quote!(#[ensures(result == (self.0 == other.0))]);
    let single = |trait_path, method| {
        vec![FlagDeclaration {
            ty: parse_quote!(windows::Win32::Foundation::FLAG),
            trait_path,
            method,
        }]
    };
    for (declarations, diagnostic) in [
        (vec![], "no external flag contracts"),
        (
            fixture(parse_quote!(other::Win32::Foundation::FLAG), attrs.clone()),
            "expected a projected windows flag type",
        ),
        (
            fixture(
                parse_quote!(windows::Win32::Foundation::FLAG<u8>),
                attrs.clone(),
            ),
            "expected a plain flag or trait path",
        ),
        (
            single(
                None,
                parse_quote!(#attrs fn contains(&self, other: Self) -> bool;),
            ),
            "incomplete set of flag methods",
        ),
        (
            single(
                Some(parse_quote!(core::ops::BitXor)),
                parse_quote!(
                    #[ensures(result.0 == self.0)]
                    fn bitor(self, other: Self) -> Self;
                ),
            ),
            "unsupported flag method or trait",
        ),
        (
            single(
                Some(parse_quote!(core::ops::Not)),
                parse_quote!(
                    #[ensures(result.0 == other.0)]
                    fn not(self) -> Self;
                ),
            ),
            "unsupported flag expression",
        ),
        (
            single(
                Some(parse_quote!(core::ops::BitOrAssign)),
                parse_quote!(
                    #[ensures(result.0 == self.0)]
                    fn bitor_assign(&mut self, other: Self);
                ),
            ),
            "unsupported flag expression",
        ),
    ] {
        let err = flags::compile(declarations).unwrap_err().to_string();
        assert!(err.ends_with(diagnostic), "{err}");
    }
}

#[cfg(feature = "flag-tests")]
#[test]
fn captured_catalog_produces_one_six_method_test_per_type() {
    let file = generated(windows_creusot::flag_declarations());
    let inventory: serde_json::Value =
        serde_json::from_str(include_str!("../../metadata/flags.json")).unwrap();
    let types = inventory["types"].as_array().unwrap();
    assert_eq!(file.items.len(), types.len());
    for (item, record) in file.items.iter().zip(types) {
        let Item::Fn(f) = item else { panic!() };
        let ty: syn::Path = syn::parse_str(record["path"].as_str().unwrap()).unwrap();
        assert_eq!(f.block.stmts[0], parse_quote!(use #ty as F;));
        assert_eq!(checks(item).len(), 6);
    }
}
