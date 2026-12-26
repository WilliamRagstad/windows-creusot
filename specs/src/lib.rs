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
    // The mask-method template interpolates #ty with quote!.
    macro_rules! tokens {
        ($($body:tt)*) => { quote::quote! { $($body)* } };
    }
    macro_rules! declarations {
        // Expanding quote! per token makes the generated capture code much
        // larger than the declarations themselves. Re-lex each complete
        // extern_spec! body once when the opt-in inventory is requested.
        ($($body:tt)*) => {
            stringify!($($body)*)
                .parse::<proc_macro2::TokenStream>()
                .expect(concat!("invalid external declaration tokens in ", file!()))
        };
    }
    #[allow(unused_imports)]
    pub(super) use {declarations, tokens};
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
                        use capture::declarations as extern_spec;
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

#[cfg(all(windows, creusot, feature = "winrt-string"))]
#[path = "models/winrt_string.rs"]
pub mod winrt_string;

#[cfg(all(windows, creusot, feature = "winrt-error"))]
#[path = "models/winrt_error.rs"]
pub mod winrt_error;

#[cfg(all(windows, creusot, feature = "winrt-ui"))]
#[path = "windows/UI/colors.rs"]
mod colors;

#[cfg(all(windows, creusot, feature = "winrt-uiautomation"))]
#[path = "models/uiautomation.rs"]
pub mod uiautomation;

#[cfg(all(windows, creusot, feature = "winrt-uiautomation"))]
#[path = "windows/UI/UIAutomation/host.rs"]
mod uiautomation_host;

#[cfg(all(windows, creusot, feature = "winrt-uiautomation"))]
#[path = "windows/UI/UIAutomation/Core/threading.rs"]
mod uiautomation_threading;

#[cfg(all(windows, creusot, feature = "winrt-ui-text"))]
#[path = "windows/UI/Text/font_weights.rs"]
mod font_weights;

#[cfg(all(windows, creusot, feature = "winrt-globalization"))]
#[path = "windows/Globalization/currency.rs"]
pub mod currency;

#[cfg(all(windows, creusot, feature = "winrt-bluetooth"))]
#[path = "windows/Devices/Bluetooth/GenericAttributeProfile/gatt.rs"]
mod gatt;

#[cfg(all(windows, creusot, feature = "winrt-bluetooth"))]
#[path = "windows/Devices/Bluetooth/Advertisement/data_types.rs"]
mod data_types;

#[cfg(all(windows, creusot, feature = "winrt-bluetooth"))]
#[path = "windows/Devices/Bluetooth/appearance.rs"]
pub mod appearance;

#[cfg(all(windows, creusot, feature = "winrt-buffer"))]
#[path = "windows/Storage/Streams/buffer.rs"]
pub mod buffer;

#[cfg(all(windows, creusot, feature = "winrt-networking"))]
#[path = "windows/Networking/hostname.rs"]
pub mod hostname;

#[cfg(all(windows, creusot, feature = "winrt-bluetooth"))]
#[path = "windows/Devices/Bluetooth/values.rs"]
pub mod appearance_values;

#[cfg(all(windows, creusot, feature = "winrt-bluetooth"))]
#[path = "windows/Devices/Bluetooth/GenericAttributeProfile/presentation.rs"]
pub mod presentation;

#[cfg(all(windows, creusot, feature = "winrt-http"))]
#[path = "windows/Web/Http/method.rs"]
pub mod http_method;

#[cfg(all(windows, creusot, feature = "winrt-ml"))]
#[path = "windows/AI/MachineLearning/kinds.rs"]
pub mod ml_kinds;

#[cfg(all(windows, creusot, feature = "winrt-json"))]
#[path = "windows/Data/Json/scalars.rs"]
pub mod json;

/// Verification-only projections and resource relations over the original bindings.
#[cfg(all(
    windows,
    creusot,
    any(
        feature = "value-models",
        feature = "proof-win32-gdiplus",
        feature = "wdk-kernel",
        feature = "wdk-native",
        feature = "wdk-services",
        feature = "wdk-files",
        feature = "wdk-wfp",
        feature = "resource-models",
        any(
            feature = "globalization",
            feature = "proof-text",
            feature = "storage-filesystem",
            feature = "system-information",
            feature = "system-environment"
        ),
        feature = "winrt-stream-models",
        feature = "winrt-async-models"
    )
))]
pub mod models {
    #[cfg(feature = "resource-models")]
    pub mod allocation;
    #[cfg(feature = "proof-win32-gdiplus")]
    pub mod gdiplus;
    #[cfg(feature = "value-models")]
    pub mod geometry;
    #[cfg(feature = "resource-models")]
    pub mod resource;
    #[cfg(feature = "resource-models")]
    pub mod snmp;
    #[cfg(feature = "winrt-stream-models")]
    pub mod streams;
    #[cfg(feature = "resource-models")]
    pub mod synchronization;
    #[cfg(any(feature = "globalization", feature = "proof-text"))]
    pub mod utf8;
    #[cfg(feature = "value-models")]
    pub mod value;
    #[cfg(any(
        feature = "wdk-kernel",
        feature = "wdk-native",
        feature = "wdk-services",
        feature = "wdk-files",
        feature = "wdk-wfp"
    ))]
    pub mod wdk;
    #[cfg(any(
        feature = "globalization",
        feature = "proof-text",
        feature = "storage-filesystem",
        feature = "system-information",
        feature = "system-environment"
    ))]
    pub mod wide;
    #[cfg(feature = "resource-models")]
    pub mod win32_lease;
    #[cfg(feature = "winrt-async-models")]
    pub mod winrt_async;
}

// Each catalog entry is enabled independently. Ordinary builds omit the entire module.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
mod flags;

#[cfg(feature = "codegen")]
pub use flags::flag_declarations;

#[cfg(all(windows, creusot))]
mod handles;

// Generated namespace modules only exist during verification.
#[cfg(all(windows, creusot, feature = "projection"))]
pub mod projection;
