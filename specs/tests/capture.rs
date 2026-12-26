#![cfg(feature = "codegen")]

use pearlite_syn::{EnsuresTerm, Term};
use windows_creusot::{Contract, logic_definitions, sources};

#[test]
fn postconditions_keep_their_own_result_pattern() {
    let contract = Contract::from_item(
        vec![syn::parse_quote!(example)],
        syn::parse_quote! {
            #[requires(n@ > 0)]
            #[ensures(|answer| answer@ == n@)]
            unsafe fn identity(n: u32) -> u32;
        },
    )
    .unwrap();
    assert_eq!(contract.requires.len(), 1);
    let [EnsuresTerm::EnsuresClosure(closure)] = contract.ensures.as_slice() else {
        panic!("lost result binder");
    };
    assert!(matches!(&closure.result, syn::Pat::Ident(p) if p.ident == "answer"));
}

#[test]
fn capture_respects_the_selected_features_and_preserves_original_signatures() {
    let sources = sources();
    let conversion = sources
        .iter()
        .find(|s| s.path.ends_with("/Globalization/conversion.rs"));
    assert_eq!(
        conversion.is_some(),
        cfg!(any(feature = "globalization", feature = "codegen-all"))
    );
    if let Some(source) = conversion {
        assert_eq!(source.feature, "globalization");
        assert!(!source.imports.is_empty());
        let contract = &source.contracts[0];
        assert_eq!(contract.sig.ident, "MultiByteToWideChar");
        assert_eq!(contract.path, ["windows", "Win32", "Globalization"]);
        assert!(contract.sig.unsafety.is_some());
        assert_eq!(contract.sig.inputs.len(), 4);
        assert!(contract.requires.len() > 1 && contract.ensures.len() > 1);
    }

    let models = logic_definitions();
    let count = models.iter().find(|m| m.sig.ident == "strict_count");
    assert_eq!(
        count.is_some(),
        cfg!(any(
            feature = "codegen-all",
            feature = "globalization",
            feature = "proof-text"
        ))
    );
    if let Some(def) = count {
        assert_eq!(def.path, ["crate", "models", "utf8"]);
        assert!(!def.imports.is_empty());
        assert!(
            matches!(&def.body, Some(Term::Block(b)) if matches!(b.stmts.first(), Some(pearlite_syn::TermStmt::Local(_))))
        );
    }
    assert_eq!(
        models
            .iter()
            .any(|m| m.path == ["crate", "models", "resource", "handles"]),
        cfg!(any(feature = "codegen-all", feature = "resource-models")),
    );
}

#[cfg(feature = "codegen-all")]
#[test]
fn every_model_logic_function_is_captured_once() {
    use std::{collections::BTreeSet, fs, path::Path};

    fn visit(dir: &Path, functions: &mut BTreeSet<(String, String)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, functions);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
                for item in file.items {
                    if let syn::Item::Fn(f) = item
                        && f.attrs.iter().any(|a| a.path().is_ident("logic"))
                    {
                        let source = path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap();
                        let source =
                            format!("specs/{}", source.to_string_lossy().replace('\\', "/"));
                        functions.insert((source, f.sig.ident.to_string()));
                    }
                }
            }
        }
    }

    let mut expected = BTreeSet::new();
    visit(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/models"),
        &mut expected,
    );
    for def in logic_definitions() {
        assert!(expected.remove(&(def.source.to_owned(), def.sig.ident.to_string())));
        if def.rust_body.stmts.is_empty() {
            assert!(def.body.is_none());
        } else {
            assert!(
                def.body.is_some(),
                "missing Pearlite body for {}",
                def.sig.ident
            );
        }
    }
    assert!(expected.is_empty(), "missing definitions: {expected:?}");
}
