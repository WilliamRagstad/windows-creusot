//! Translate external declarations into typed inputs, generators, calls and checks.
mod automation;
mod bounds;
mod constants;
mod declarations;
mod expr;
mod testability;

use declarations::Declarations;
use expr::Kind;
use pearlite_syn::Term;
use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, format_ident, quote};
use std::collections::{BTreeMap, BTreeSet};
use syn::{Error, FnArg, ForeignItemFn, Pat, Result, ReturnType, Type, parse_quote};
use testability::Decision;

#[derive(Debug)]
pub struct Generated {
    pub suite: TokenStream,
    pub automation: TokenStream,
    pub contracts: Vec<Decision>,
}

struct Clauses {
    requires: Vec<Term>,
    ensures: Vec<Term>,
}

impl Clauses {
    fn parse(item: &ForeignItemFn) -> Result<Self> {
        let mut requires = Vec::new();
        let mut ensures = Vec::new();
        for attr in &item.attrs {
            if attr.path().is_ident("requires") {
                requires.push(attr.parse_args()?);
            } else if attr.path().is_ident("ensures") {
                ensures.push(attr.parse_args()?);
            } else if !attr.path().is_ident("doc") {
                return Err(Error::new_spanned(attr, "unsupported contract attribute"));
            }
        }
        if ensures.is_empty() && requires.is_empty() {
            return Err(Error::new_spanned(&item.sig, "contract has no ensures"));
        }
        Ok(Self { requires, ensures })
    }
}

pub fn compile(tokens: TokenStream) -> Result<Generated> {
    let mut contracts = vec![];
    let mut automation = TokenStream::new();
    let Declarations(items) = syn::parse2(tokens)?;
    let mut names = BTreeSet::new();
    let mut symbols = BTreeSet::new();
    let mut definitions = Vec::new();
    let mut registrations = Vec::new();
    for (index, (path, item)) in items.into_iter().enumerate() {
        let api = &item.sig.ident;
        let qualified = path
            .iter()
            .chain([api])
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("::");
        if !names.insert(qualified.clone()) {
            return Err(Error::new_spanned(
                api,
                "duplicate contract name at same path",
            ));
        }
        // Keep Rust identifiers private to the generator. CLI selection and
        // witness identity always use the full path, even for unique names.
        let symbol = if !symbols.contains(&api.to_string()) && !api.to_string().starts_with("__wc")
        {
            api.clone()
        } else {
            format_ident!("__wc{index}")
        };
        let clauses = Clauses::parse(&item)
            .map_err(|e| Error::new_spanned(api, format!("{qualified}: {e}")))?;
        let mut decision = Decision::new(qualified);
        if item.vis != syn::Visibility::Inherited {
            return Err(Error::new_spanned(&item, "expected inherited visibility"));
        } else if clauses.ensures.is_empty() {
            // Only reviewed domain-only contracts can omit a result predicate.
            // Dropping the last postcondition elsewhere is still a build error.
            if !matches!(
                decision.id.as_str(),
                "windows::Wdk::Storage::FileSystem::RtlRandom"
                    | "windows::Wdk::Storage::FileSystem::RtlRandomEx"
            ) {
                return Err(Error::new_spanned(api, "contract has no ensures"));
            }
            decision.block("input-only", "only seed preconditions are established");
        } else if let Some(adapter) = automation::adapter(&path, &item.sig) {
            automation.extend(adapter.generate(api, &clauses, &mut decision));
        } else if let Some(definition) = compile_item(&path, &item, &symbol, clauses, &mut decision)
            .map_err(|e| Error::new_spanned(api, format!("{}: {e}", decision.id)))?
        {
            symbols.insert(symbol.to_string());
            definitions.push(definition);
            registrations.push(quote!(crate::runtime::descriptor::<#symbol>()));
        }
        contracts.push(decision);
    }
    contracts.sort_by(|a, b| a.id.cmp(&b.id));
    let suite = quote! {
        use proptest::strategy::{BoxedStrategy, Just, Strategy};
        use crate::runtime::Contract;
        #(#definitions)*
        pub fn suite() -> Vec<crate::runtime::Descriptor> {
            vec![#(#registrations),*]
        }
    };
    Ok(Generated {
        suite,
        automation,
        contracts,
    })
}

// Only these bindings have been reviewed for calls from safe, owned inputs.
// This list contains no expected values or precondition constants.
fn reviewed(path: &[Ident], name: &Ident, kinds: &[Kind], result: Kind) -> bool {
    use Kind::*;
    let namespace = path
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("::");
    matches!(
        (namespace.as_str(), name.to_string().as_str(), kinds, result),
        (
            "windows::Win32::NetworkManagement::IpHelper",
            "GetFriendlyIfIndex",
            [U32],
            U32
        ) | (
            "windows::Win32::Foundation",
            "RtlNtStatusToDosError",
            [Status],
            U32
        ) | (
            "windows::Win32::Security",
            "GetSidLengthRequired",
            [U8],
            U32
        ) | (
            "windows::Win32::Globalization",
            "ubrk_countAvailable"
                | "ucal_countAvailable"
                | "ucnv_countAvailable"
                | "ucol_countAvailable"
                | "udat_countAvailable"
                | "uloc_countAvailable"
                | "unum_countAvailable",
            [],
            I32
        ) | (
            "windows::Win32::Globalization",
            "MultiByteToWideChar",
            [U32, Flags, Bytes, Output],
            I32
        ) | (
            "windows::Win32::Globalization",
            "LCIDToLocaleName",
            [U32, Output, U32],
            I32
        ) | (
            "windows::Win32::Globalization",
            "GetACP" | "GetOEMCP",
            [],
            U32
        ) | (
            "windows::Win32::Globalization",
            "GetSystemDefaultLocaleName" | "GetUserDefaultLocaleName",
            [WideOutput],
            I32
        ) | (
            "windows::Win32::Globalization",
            "GetLocaleInfoW",
            [U32, U32, Output],
            I32
        ) | (
            "windows::Win32::Globalization",
            "u_isIDIgnorable"
                | "u_isIDPart"
                | "u_isIDStart"
                | "u_isISOControl"
                | "u_isJavaIDPart"
                | "u_isJavaIDStart"
                | "u_isJavaSpaceChar"
                | "u_isMirrored"
                | "u_isUAlphabetic"
                | "u_isULowercase"
                | "u_isUUppercase"
                | "u_isUWhiteSpace"
                | "u_isWhitespace"
                | "u_isalnum"
                | "u_isalpha"
                | "u_isbase"
                | "u_isblank"
                | "u_iscntrl"
                | "u_isdefined"
                | "u_isdigit"
                | "u_isgraph"
                | "u_islower"
                | "u_isprint"
                | "u_ispunct"
                | "u_isspace"
                | "u_istitle"
                | "u_isupper"
                | "u_isxdigit"
                | "u_charType",
            [I32],
            I8
        ) | (
            "windows::Win32::Globalization",
            "u_charDigitValue"
                | "u_tolower"
                | "u_toupper"
                | "u_totitle"
                | "u_charMirror"
                | "u_getBidiPairedBracket"
                | "ucol_primaryOrder"
                | "ucol_secondaryOrder"
                | "ucol_tertiaryOrder",
            [I32],
            I32
        ) | (
            "windows::Win32::Globalization",
            "u_getCombiningClass",
            [I32],
            U8
        ) | (
            "windows::Win32::Globalization",
            "u_foldCase",
            [I32, U32],
            I32
        ) | (
            "windows::Win32::Globalization",
            "u_digit" | "u_forDigit",
            [I32, I8],
            I32
        ) | (
            "windows::Win32::Networking::WinSock",
            "htons" | "ntohs",
            [U16],
            U16
        ) | (
            "windows::Win32::Networking::WinSock",
            "htonl" | "ntohl",
            [U32],
            U32
        ) | (
            "windows::Win32::Storage::FileSystem",
            "GetTempPathW",
            [Output],
            U32
        ) | (
            "windows::Win32::Storage::FileSystem",
            "GetLogicalDrives",
            [],
            U32
        ) | (
            "windows::Win32::System::Environment",
            "GetCurrentDirectoryW",
            [Output],
            U32
        ) | (
            "windows::Win32::System::SystemInformation",
            "GetSystemDirectoryW"
                | "GetWindowsDirectoryW"
                | "GetSystemWindowsDirectoryW"
                | "GetSystemWow64DirectoryW",
            [Output],
            U32
        ) | (
            "windows::Win32::System::Threading",
            "GetActiveProcessorCount" | "GetMaximumProcessorCount",
            [U16],
            U32
        ) | (
            "windows::Win32::System::Threading",
            "GetActiveProcessorGroupCount" | "GetMaximumProcessorGroupCount",
            [],
            U16
        ) | (
            "windows::Win32::System::Threading",
            "GetCurrentProcessorNumber",
            [],
            U32
        ) | (
            "windows::Win32::System::WindowsProgramming",
            "MulDiv",
            [I32, I32, I32],
            I32
        )
    )
}

struct Param {
    id: Ident,
    kind: Kind,
}

// Inspect the projection only after the supported owned strategies have failed.
// Optional pointers and borrows still require storage and lifetime management.
fn missing_input(ty: &Type) -> &'static str {
    match ty {
        Type::Ptr(_) => "raw-pointer",
        Type::Reference(_) => "borrowed-input",
        Type::Path(p)
            if let Some(last) = p.path.segments.last()
                && last.ident == "Option"
                && let syn::PathArguments::AngleBracketed(args) = &last.arguments
                && let Some(syn::GenericArgument::Type(inner)) = args.args.first() =>
        {
            missing_input(inner)
        }
        _ => "unsupported-input",
    }
}

impl Param {
    fn parse(arg: &FnArg, decision: &mut Decision) -> Result<Option<Self>> {
        let FnArg::Typed(p) = arg else {
            return Err(Error::new_spanned(arg, "expected typed argument"));
        };
        let Pat::Ident(binding) = &*p.pat else {
            return Err(Error::new_spanned(arg, "expected parameter name"));
        };
        let id = binding.ident.clone();
        if !p.attrs.is_empty()
            || *p.pat != parse_quote!(#id)
            || id == "result"
            || id == "__wc_units"
        {
            return Err(Error::new_spanned(arg, "invalid parameter binding"));
        }
        let types: [(Type, Kind); 10] = [
            (parse_quote!(i8), Kind::I8),
            (parse_quote!(u8), Kind::U8),
            (parse_quote!(NTSTATUS), Kind::Status),
            (parse_quote!(&mut [u16]), Kind::WideOutput),
            (parse_quote!(u16), Kind::U16),
            (parse_quote!(u32), Kind::U32),
            (parse_quote!(i32), Kind::I32),
            (parse_quote!(MULTI_BYTE_TO_WIDE_CHAR_FLAGS), Kind::Flags),
            (parse_quote!(&[u8]), Kind::Bytes),
            (parse_quote!(Option<&mut [u16]>), Kind::Output),
        ];
        let Some((_, kind)) = types.into_iter().find(|(t, _)| t == p.ty.as_ref()) else {
            decision.block(
                missing_input(&p.ty),
                format!("no input generator for {}", p.to_token_stream()),
            );
            return Ok(None);
        };
        Ok(Some(Self { id, kind }))
    }

    fn strategy(&self, (lo, hi): (i128, i128)) -> TokenStream {
        // infer intersects with the domain of each argument before conversion.
        fn scalar<T: ToTokens + PartialEq>(lo: T, hi: T) -> TokenStream {
            if lo == hi {
                quote!(Just(#lo))
            } else {
                quote!((#lo..=#hi))
            }
        }
        match self.kind {
            Kind::I8 => scalar(lo as i8, hi as i8),
            Kind::U8 => scalar(lo as u8, hi as u8),
            Kind::WideOutput => scalar(lo as usize, hi as usize),
            Kind::U16 => scalar(lo as u16, hi as u16),
            Kind::U32 | Kind::Flags => scalar(lo as u32, hi as u32),
            Kind::I32 | Kind::Status => scalar(lo as i32, hi as i32),
            Kind::Bytes | Kind::Output => {
                let (lo, hi) = (lo as usize, hi as usize);
                let generator = if self.kind == Kind::Bytes {
                    quote!(bytes)
                } else {
                    quote!(output)
                };
                quote!(crate::strategies::#generator(#lo, #hi))
            }
        }
    }
}

// Infer a product strategy from a conjunction. Only an unguarded requires
// can restrict the entire campaign. Input-only implication guards may add
// targeted draws, while the general strategy always remains reachable.
fn product(params: &[Param], env: &BTreeMap<String, Kind>, terms: &[Term]) -> Result<TokenStream> {
    if params.is_empty() {
        return Ok(quote!(Just(Self {})));
    }
    let mut limits = bounds::infer(env, terms)?;
    let aliases = bounds::unify(env, terms, &mut limits)?;
    let mut generators = Vec::new();
    let mut draws = Vec::new();
    let mut init = Vec::new();
    for p in params {
        let id = &p.id;
        if let Some(source) = aliases.get(&id.to_string()) {
            let from: Ident = syn::parse_str(source)?;
            init.push(quote!(#id: #from));
        } else {
            generators.push(p.strategy(limits[&id.to_string()]));
            draws.push(id);
            init.push(quote!(#id));
        }
    }
    Ok(quote!((#(#generators,)*).prop_map(|(#(#draws,)*)| Self { #(#init),* })))
}

fn compile_item(
    path: &[Ident],
    item: &ForeignItemFn,
    name: &Ident,
    clauses: Clauses,
    decision: &mut Decision,
) -> Result<Option<TokenStream>> {
    let sig = &item.sig;
    let api = &sig.ident;
    if sig.unsafety.is_none()
        || sig.abi.is_some()
        || sig.constness.is_some()
        || sig.asyncness.is_some()
        || sig.variadic.is_some()
    {
        decision.block("unsupported-signature", "expected an unsafe Rust binding");
    }
    if sig.generics != syn::Generics::default() {
        decision.block(
            "generic-binding",
            format!(
                "no concrete inputs selected for {}",
                sig.generics.to_token_stream()
            ),
        );
    }
    let mut params = vec![];
    for arg in &sig.inputs {
        if let Some(p) = Param::parse(arg, decision)? {
            params.push(p);
        }
    }
    let (result_kind, return_type) = match &sig.output {
        ReturnType::Type(_, t) if **t == parse_quote!(i8) => (Kind::I8, t),
        ReturnType::Type(_, t) if **t == parse_quote!(u8) => (Kind::U8, t),
        ReturnType::Type(_, t) if **t == parse_quote!(i32) => (Kind::I32, t),
        ReturnType::Type(_, t) if **t == parse_quote!(u32) => (Kind::U32, t),
        ReturnType::Type(_, t) if **t == parse_quote!(u16) => (Kind::U16, t),
        output => {
            let projection = match output {
                ReturnType::Type(_, ty) => ty.to_token_stream().to_string(),
                ReturnType::Default => "()".into(),
            };
            decision.block(
                "unsupported-result",
                format!("no result adapter for {projection}"),
            );
            return Ok(None);
        }
    };
    if !decision.reasons.is_empty() {
        return Ok(None);
    }
    let kinds = params.iter().map(|p| p.kind).collect::<Vec<_>>();
    if !reviewed(path, api, &kinds, result_kind) {
        decision.block("unreviewed-call", "unreviewed Win32 call or signature");
        return Ok(None);
    }
    let env = params
        .iter()
        .map(|p| (p.id.to_string(), p.kind))
        .collect::<BTreeMap<_, _>>();
    if env.len() != params.len() {
        return Err(Error::new_spanned(sig, "duplicate parameter name"));
    }
    let Clauses { requires, ensures } = clauses;
    let mut pre = vec![];
    for (i, term) in requires.iter().enumerate() {
        match expr::lower(term, &env, false) {
            Ok(check) => pre.push(check),
            Err(error) => decision.unsupported("requires", i, error),
        }
    }
    if !decision.reasons.is_empty() {
        return Ok(None);
    }
    let general = match product(&params, &env, &requires) {
        Ok(strategy) => strategy,
        Err(error) => {
            decision.block("infeasible-inputs", error);
            return Ok(None);
        }
    };
    let post = decision.checks(
        "wincheck",
        ensures.iter().map(|t| {
            if let Some((hyp, cons)) = expr::top_implication(t) {
                let guard = expr::lower(hyp, &env, true)?;
                let check = expr::lower(cons, &env, true)?;
                Ok(quote!(if #guard { Some(#check) } else { None }))
            } else {
                let check = expr::lower(t, &env, true)?;
                Ok(quote!(Some(#check)))
            }
        }),
    );
    if post.is_empty() {
        return Ok(None);
    }
    let ensures: Vec<_> = decision
        .checked_ensures
        .iter()
        .map(|&i| &ensures[i - 1])
        .collect();
    let qualified = &decision.id;
    let mut strategies = vec![general];
    for term in &ensures {
        if let Some((guard, _)) = expr::top_implication(term)
            && expr::lower(guard, &env, false).is_ok()
        {
            let mut focused = requires.clone();
            focused.push(guard.clone());
            // A guard outside the sampling budget must not erase the base domain.
            if let Ok(strategy) = product(&params, &env, &focused) {
                strategies.push(strategy);
            }
        }
    }
    let strategy = if strategies.len() == 1 {
        strategies.pop().unwrap()
    } else {
        quote!(proptest::prop_oneof![#(#strategies),*])
    };
    let max = bounds::MAX_ELEMENTS;
    let mut fields = Vec::new();
    let mut bindings = Vec::new();
    let mut budget = Vec::new();
    let mut args = Vec::new();
    let mut setup = Vec::new();
    let mut output = quote!(Vec::new());
    if kinds
        .iter()
        .filter(|k| matches!(k, Kind::Output | Kind::WideOutput))
        .count()
        > 1
    {
        return Err(Error::new_spanned(sig, "ambiguous wide output observation"));
    }
    for p in &params {
        let id = &p.id;
        let (ty, arg) = match p.kind {
            Kind::I8 => (quote!(i8), quote!(self.#id)),
            Kind::U8 => (quote!(u8), quote!(self.#id)),
            Kind::WideOutput => {
                let buf = format_ident!("buffer_{}", id);
                budget.push(quote!(self.#id <= #max));
                // A zero-filled destination would hide a missing NUL terminator.
                setup.push(quote!(let mut #buf = vec![u16::MAX; self.#id.max(1)];));
                output = quote!({ #buf.truncate(self.#id); #buf });
                (quote!(usize), quote!(&mut #buf[..self.#id]))
            }
            Kind::U16 => (quote!(u16), quote!(self.#id)),
            Kind::U32 => (quote!(u32), quote!(self.#id)),
            Kind::I32 => (quote!(i32), quote!(self.#id)),
            Kind::Status => (quote!(i32), quote!(::windows::core::NTSTATUS(self.#id))),
            Kind::Flags => (
                quote!(u32),
                quote!(::windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS(self.#id)),
            ),
            Kind::Bytes => {
                budget.push(quote!(self.#id.len() <= #max));
                (quote!(Vec<u8>), quote!(&self.#id))
            }
            Kind::Output => {
                let buf = format_ident!("buffer_{}", id);
                budget.push(quote!(self.#id.unwrap_or(0) <= #max));
                setup.push(quote!(let mut #buf = self.#id.map(|n| vec![u16::MAX; n.max(1)]);));
                output = quote!({
                    let mut units = #buf.unwrap_or_default();
                    units.truncate(self.#id.unwrap_or(0));
                    units
                });
                (
                    quote!(Option<usize>),
                    quote!(#buf.as_mut().map(|b| &mut b[..self.#id.unwrap()])),
                )
            }
        };
        fields.push(quote!(pub #id: #ty));
        bindings.push(if p.kind == Kind::Bytes {
            quote!(let #id = self.#id.as_slice();)
        } else {
            quote!(let #id = self.#id;)
        });
        args.push(arg);
    }
    let within_budget = if budget.is_empty() {
        quote!(true)
    } else {
        quote!(#(#budget)&&*)
    };
    let clause = |t: &Term| t.to_token_stream().to_string().replace("== >", "==>");
    let pre_names = requires.iter().map(clause);
    let post_names = ensures.iter().copied().map(clause);
    let smoke = format_ident!("properties_{}", name);
    let params = sig
        .inputs
        .iter()
        .map(|arg| match arg {
            FnArg::Typed(p) => match &*p.ty {
                ty if *ty == parse_quote!(NTSTATUS) => {
                    quote!(::windows::Win32::Foundation::NTSTATUS)
                }
                ty if *ty == parse_quote!(MULTI_BYTE_TO_WIDE_CHAR_FLAGS) => {
                    quote!(::windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS)
                }
                ty => quote!(#ty),
            },
            _ => unreachable!("checked above"),
        })
        .collect::<Vec<_>>();
    let signature = quote!(unsafe fn(#(#params),*) -> #return_type).to_string();
    Ok(Some(quote! {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct #name { #(#fields),* }

        impl Contract for #name {
            const NAME: &'static str = #qualified;
            const SIGNATURE: &'static str = #signature;
            const REQUIRES: &'static [&'static str] = &[#(#pre_names),*];
            const ENSURES: &'static [&'static str] = &[#(#post_names),*];

            fn strategy() -> BoxedStrategy<Self> {
                #strategy
                    .prop_filter("requires", |input| input.accepts())
                    .boxed()
            }
            fn in_budget(&self) -> bool { #within_budget }

            #[allow(unused_variables)]
            fn requires(&self) -> Vec<bool> {
                #(#bindings)*
                vec![#(#pre),*]
            }

            #[allow(unused_variables)]
            fn ensures(&self, result: i64, __wc_units: &[u16]) -> Vec<Option<bool>> {
                #(#bindings)*
                vec![#(#post),*]
            }

            #[cfg(windows)]
            fn invoke(&self) -> crate::runtime::Sample {
                assert!(self.accepts(), "rejected before native invocation");
                #(#setup)*
                // SAFETY: reviewed paths only. Each mutable slice owns its storage,
                // lengths fit i32 and zero-capacity slices retain a backing allocation.
                type Binding = unsafe fn(#(#params),*) -> #return_type;
                let binding: Binding = ::#(#path::)*#api;
                let value = i64::from(unsafe { binding(#(#args),*) });
                (value, #output)
            }
        }
        #[cfg(test)]
        #[test]
        #[allow(non_snake_case)]
        fn #smoke() {
            crate::runtime::smoke::<#name>();
        }
    }))
}
