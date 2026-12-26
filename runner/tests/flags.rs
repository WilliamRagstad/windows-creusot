#[path = "../codegen/flags.rs"]
mod flags;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, File, Item, Stmt, parse_quote};

fn fixture(ty: TokenStream, contains: TokenStream) -> TokenStream {
    quote! {
        impl #ty {
            #contains
            fn contains(&self, other: Self) -> bool;
        }
        impl core::ops::BitOr for #ty {
            #[ensures(result.0 == (self.0 | other.0))]
            fn bitor(self, other: Self) -> Self;
        }
        impl core::ops::BitAnd for #ty {
            #[ensures(result.0 == (self.0 & other.0))]
            fn bitand(self, other: Self) -> Self;
        }
        impl core::ops::Not for #ty {
            #[ensures(result.0 == !self.0)]
            fn not(self) -> Self;
        }
        impl core::ops::BitOrAssign for #ty {
            #[ensures((^self).0 == (self.0 | other.0))]
            fn bitor_assign(&mut self, other: Self);
        }
        impl core::ops::BitAndAssign for #ty {
            #[ensures((^self).0 == (self.0 & other.0))]
            fn bitand_assign(&mut self, other: Self);
        }
    }
}

fn one(attrs: TokenStream) -> TokenStream {
    fixture(quote!(windows::Win32::Foundation::FLAG), attrs)
}

fn generated(input: TokenStream) -> File {
    syn::parse2(flags::compile(input).unwrap()).unwrap()
}

fn checks(item: &Item) -> Vec<Expr> {
    let Item::Fn(f) = item else { panic!() };
    assert!(f.attrs[0].path().is_ident("test"));
    let Some(Stmt::Expr(Expr::Call(driver), _)) = f.block.stmts.last() else {
        panic!()
    };
    assert_eq!(*driver.func, parse_quote!(crate::flag_cases));
    assert_eq!(
        driver.args[1],
        parse_quote!(&[
            "bitand",
            "bitand_assign",
            "bitor",
            "bitor_assign",
            "contains",
            "not"
        ])
    );
    let Expr::Closure(callback) = &driver.args[2] else {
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
    let second = fixture(quote!(windows::Win32::Storage::FLAG), attrs.clone());
    let winrt = fixture(quote!(windows::Storage::FLAG), attrs.clone());
    let wdk = fixture(quote!(windows::Wdk::Storage::FLAG), attrs);
    let file = generated(quote!(#first #second #winrt #wdk));
    assert_eq!(file.items.len(), 4);
    for item in &file.items {
        assert_eq!(checks(item).len(), 6);
    }
    assert!(flags::compile(quote!(#first #first)).is_err());
}

#[test]
fn unsupported_clauses_and_out_of_scope_projections_fail_closed() {
    for attrs in [
        quote!(),
        quote!(#[requires(result)]),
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
    for (tokens, diagnostic) in [
        (quote!(), "no external flag contracts"),
        (
            fixture(quote!(other::Win32::Foundation::FLAG), attrs.clone()),
            "expected a projected windows flag type",
        ),
        (
            quote!(impl windows::Win32::Foundation::FLAG {
                #attrs fn contains(&self, other: Self) -> bool;
            }),
            "incomplete set of flag methods",
        ),
        (
            quote!(impl core::ops::BitXor for windows::Win32::Foundation::FLAG {
                #[ensures(result.0 == self.0)] fn bitor(self, other: Self) -> Self;
            }),
            "unsupported flag method or trait",
        ),
        (
            quote!(impl core::ops::Not for windows::Win32::Foundation::FLAG {
                #[ensures(result.0 == other.0)] fn not(self) -> Self;
            }),
            "unsupported flag expression",
        ),
        (
            quote!(impl core::ops::BitOrAssign for windows::Win32::Foundation::FLAG {
                #[ensures(result.0 == self.0)] fn bitor_assign(&mut self, other: Self);
            }),
            "unsupported flag expression",
        ),
    ] {
        let err = flags::compile(tokens).unwrap_err().to_string();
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
