//! External specifications for Microsoft's windows crate.
//! Enable only the domains used by the downstream Creusot build.

#![recursion_limit = "512"]

// Fold a dotted Rust path from the leaf outwards, preserving the original
// declaration tokens for both Creusot and the independent test compiler.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
#[allow(unused_macros)]
macro_rules! win32_spec {
    (mod $($path:ident).+ { $($items:tt)* }) => {
        win32_spec!{ @wrap [$($path).+] { $($items)* } [] }
    };
    (@wrap [$leaf:ident] { $($items:tt)* } [$($parents:ident)*]) => {
        win32_spec!{ @emit [$($parents)*] { mod $leaf { $($items)* } } }
    };
    (@wrap [$first:ident $(.$tail:ident)+] { $($items:tt)* } [$($parents:ident)*]) => {
        win32_spec!{ @wrap [$($tail).+] { $($items)* } [$first $($parents)*] }
    };
    (@emit [$head:ident $($tail:ident)*] { $($items:tt)* }) => {
        win32_spec!{ @emit [$($tail)*] { mod $head { $($items)* } } }
    };
    (@emit [] { $($items:tt)* }) => { extern_spec! { $($items)* } };
}

#[cfg(feature = "codegen")]
#[allow(unused_macros)]
mod capture {
    macro_rules! tokens {
        ($($body:tt)*) => { quote::quote! { $($body)* } };
    }
    #[allow(unused_imports)]
    pub(super) use tokens;
}

/// One enabled group of declarations, captured before Creusot expands `extern_spec!`.
/// Available only to opt-in tools. Ordinary consumers receive no registration data.
#[cfg(feature = "codegen")]
pub struct Source {
    /// Cargo feature selecting this scope.
    pub feature: &'static str,
    /// Repository-relative source path.
    pub path: &'static str,
    /// The same Rust `use` statements visible in the specification module.
    pub imports: proc_macro2::TokenStream,
    /// Nested module declarations with the original signatures and Pearlite clauses.
    pub tokens: proc_macro2::TokenStream,
}

// Both expansions use the same files and imports. Tooling can capture every
// scope without enabling the Windows dependency features for those bindings.
macro_rules! catalog {
    ($(
        $scope:ident($feature:literal) { $($imports:item)* } => [$($source:literal),+ $(,)?]
    ),+ $(,)?) => {
        $(
            #[cfg(all(windows, creusot, feature = $feature))]
            mod $scope {
                $($imports)*
                $(include!($source);)+
            }
        )+

        /// Return enabled free-function specifications in declaration order.
        /// With `codegen-all`, capture every scope regardless of binding features.
        #[cfg(feature = "codegen")]
        pub fn sources() -> Vec<Source> {
            #[allow(unused_mut)]
            let mut out = Vec::new();
            $(
                #[cfg(any(feature = "codegen-all", feature = $feature))]
                {
                    // Bound debug stack frames by scope as the catalog grows.
                    fn append(out: &mut Vec<Source>) {
                        use capture::tokens as extern_spec;
                        let imports = quote::quote! { $($imports)* };
                        $(
                            out.push(Source {
                                feature: $feature,
                                path: concat!("specs/src/", $source),
                                imports: imports.clone(),
                                tokens: include!($source),
                            });
                        )+
                    }
                    append(&mut out);
                }
            )+
            out
        }
    };
}

include!("catalog.rs");

// WinRT static methods use native extern_spec! impls, outside the Win32
// free-function generator. The projection features are independently usable.
#[cfg(all(windows, creusot, feature = "winrt-ui"))]
#[path = "windows/UI/color_helper.rs"]
mod color_helper;
#[cfg(all(windows, creusot, feature = "winrt-foundation"))]
#[path = "windows/Foundation/guid_helper.rs"]
mod guid_helper;

/// Verification-only projections and resource relations over the original bindings.
#[cfg(all(
    windows,
    creusot,
    any(
        feature = "value-models",
        feature = "resource-models",
        any(
            feature = "globalization",
            feature = "proof-text",
            feature = "storage-filesystem",
            feature = "system-information",
            feature = "system-environment"
        ),
        feature = "winrt-stream-models"
    )
))]
pub mod models {
    #[cfg(feature = "resource-models")]
    pub mod allocation;
    #[cfg(feature = "value-models")]
    pub mod geometry;
    #[cfg(feature = "resource-models")]
    pub mod resource;
    #[cfg(feature = "winrt-stream-models")]
    pub mod streams;
    #[cfg(feature = "resource-models")]
    pub mod synchronization;
    #[cfg(any(feature = "globalization", feature = "proof-text"))]
    pub mod utf8;
    #[cfg(feature = "value-models")]
    pub mod value;
    #[cfg(any(
        feature = "globalization",
        feature = "proof-text",
        feature = "storage-filesystem",
        feature = "system-information",
        feature = "system-environment"
    ))]
    pub mod wide;
}

// Each catalog entry is enabled independently. Ordinary builds omit the entire module.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
mod flags;

#[cfg(feature = "codegen")]
pub use flags::flag_declarations;

#[cfg(all(windows, creusot))]
mod handles;
