//! Host-only views of the original declarations and logic functions.
use pearlite_syn::{EnsuresTerm, Term, TermBlock, TermStmt};
use proc_macro2::{Ident, TokenStream};
use syn::{Attribute, Error, ForeignItemFn, Item, ItemUse, Result, Signature, Stmt};

/// One enabled file in the contract catalog, in declaration order.
pub struct Source {
    pub feature: &'static str,
    pub path: &'static str,
    pub imports: TokenStream,
    pub contracts: Vec<Contract>,
}

/// A binding's original Rust declaration and its Pearlite clauses.
#[derive(Debug)]
pub struct Contract {
    /// Module segments excluding the function name.
    pub path: Vec<Ident>,
    pub sig: Signature,
    pub requires: Vec<Term>,
    pub ensures: Vec<EnsuresTerm>,
}

impl Contract {
    pub fn from_item(path: Vec<Ident>, item: ForeignItemFn) -> Result<Self> {
        if item.vis != syn::Visibility::Inherited {
            return Err(Error::new_spanned(
                item.vis,
                "expected inherited visibility",
            ));
        }
        let mut requires = Vec::new();
        let mut ensures = Vec::new();
        let context =
            |error: Error| Error::new(error.span(), format!("{}: {error}", item.sig.ident));
        for attr in &item.attrs {
            if attr.path().is_ident("requires") {
                requires.push(attr.parse_args().map_err(context)?);
            } else if attr.path().is_ident("ensures") {
                ensures.push(attr.parse_args().map_err(context)?);
            } else if !attr.path().is_ident("doc") {
                return Err(context(Error::new_spanned(
                    attr,
                    "unsupported contract attribute",
                )));
            }
        }
        if ensures.is_empty() {
            return Err(context(Error::new_spanned(
                &item.sig,
                "contract has no ensures",
            )));
        }
        Ok(Self {
            path,
            sig: item.sig,
            requires,
            ensures,
        })
    }
}

// Let Rust split items and syn parse each signature. Never construct or
// reparse the nested extern_spec! module tree on this path.
#[allow(unused_macros)]
macro_rules! contracts {
    ([$($path:ident).+] { $($item:item)+ }) => {{
        let path = vec![$(syn::parse_quote!($path)),+];
        vec![$(
            $crate::Contract::from_item(path.clone(), syn::parse_quote!($item))
                .unwrap_or_else(|error| panic!("{}: {error}", file!()))
        ),+]
    }};
}
#[allow(unused_imports)]
pub(super) use contracts;

/// A model function and its original Rust context, including proof-only lemmas.
#[derive(Clone, Debug)]
pub struct LogicDefinition {
    /// Absolute crate path excluding the function name.
    pub path: Vec<Ident>,
    pub source: &'static str,
    pub imports: Vec<ItemUse>,
    pub sig: Signature,
    pub attrs: Vec<Attribute>,
    /// None for lemma stubs and bodies outside a single Pearlite block.
    pub body: Option<Term>,
    pub rust_body: Box<syn::Block>,
}

fn logic_body(stmts: &[Stmt]) -> Result<Option<Term>> {
    let mac = match stmts {
        [Stmt::Macro(m)] if m.semi_token.is_none() => &m.mac,
        [Stmt::Expr(syn::Expr::Macro(m), None)] => &m.mac,
        _ => return Ok(None),
    };
    if !mac.path.is_ident("pearlite") {
        return Ok(None);
    }
    let mut stmts = mac.parse_body_with(TermBlock::parse_within)?;
    if let [TermStmt::Expr(term)] = &mut stmts[..] {
        return Ok(Some(term.clone()));
    }
    Ok(Some(Term::Block(TermBlock {
        brace_token: Default::default(),
        stmts,
    })))
}

// include_str! records Cargo dependencies even for models that are only
// reached transitively through other model calls.
#[allow(unused_macros)]
macro_rules! model {
    ($out:ident, $module:ident $(, $child:ident)?) => {{
        const SOURCE: &str = concat!("specs/src/models/", stringify!($module), $("/", stringify!($child),)? ".rs");
        let text = include_str!(concat!("models/", stringify!($module), $("/", stringify!($child),)? ".rs"));
        let path = syn::parse_quote!(crate::models::$module $(::$child)?);
        $crate::capture::collect(&mut $out, path, SOURCE, text)
            .unwrap_or_else(|error| panic!("{SOURCE}: {error}"));
    }};
}
#[allow(unused_imports)]
pub(super) use model;

#[allow(dead_code)] // With no enabled model features the catalog is empty.
pub(super) fn collect(
    out: &mut Vec<LogicDefinition>,
    module: syn::Path,
    source: &'static str,
    text: &str,
) -> Result<()> {
    let file = syn::parse_file(text)?;
    let path: Vec<_> = module.segments.into_iter().map(|s| s.ident).collect();
    let imports: Vec<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Use(import) => Some(import.clone()),
            _ => None,
        })
        .collect();
    for item in file.items {
        let Item::Fn(f) = item else { continue };
        if !f.attrs.iter().any(|a| a.path().is_ident("logic")) {
            continue;
        }
        let body = logic_body(&f.block.stmts)
            .map_err(|error| Error::new(error.span(), format!("{}: {error}", f.sig.ident)))?;
        out.push(LogicDefinition {
            path: path.clone(),
            source,
            imports: imports.clone(),
            sig: f.sig,
            attrs: f.attrs,
            body,
            rust_body: f.block,
        });
    }
    Ok(())
}
