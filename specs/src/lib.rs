//! External specifications for Microsoft's windows crate.
//! Enable only the domains used by the downstream Creusot build.

#![recursion_limit = "512"]

// Dispatch before folding the namespace. Only the verifier needs nested modules.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
#[allow(unused_macros)]
macro_rules! win32_spec {
    (mod $($path:ident).+ { $($items:tt)* }) => {
        emit_win32!{ [$($path).+] { $($items)* } }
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
mod capture;

#[cfg(feature = "codegen")]
pub use capture::{Contract, LogicDefinition, Source};

// Both expansions use the same files and imports. Tooling can capture every
// scope without enabling the Windows dependency features for those bindings.
macro_rules! catalog {
    ($(
        $scope:ident($feature:literal) { $($imports:item)* } => [$($source:literal),+ $(,)?]
    ),+ $(,)?) => {
        $(
            #[cfg(all(windows, creusot, feature = $feature))]
            mod $scope {
                macro_rules! emit_win32 {
                    ($path:tt $items:tt) => {
                        win32_spec! { @wrap $path $items [] }
                    };
                }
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
                        use capture::contracts as emit_win32;
                        let imports = quote::quote! { $($imports)* };
                        $(
                            out.push(Source {
                                feature: $feature,
                                path: concat!("specs/src/", $source),
                                imports: imports.clone(),
                                contracts: include!($source),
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

// Keep the feature conditions shared by the verifier and the build host.
// Nested modules are declared in their parent Rust files.
macro_rules! model_catalog {
    ($($module:ident $({$($child:ident),+})? => $gate:meta),+ $(,)?) => {
        /// Verification-only projections and resource relations over the original bindings.
        #[cfg(all(windows, creusot, any($($gate),+)))]
        pub mod models {
            $(
                #[cfg($gate)]
                pub mod $module;
            )+
        }

        /// The same model files selected by the verification features, or all
        /// files with `codegen-all`. Reading them does not require the bindings.
        #[cfg(feature = "codegen")]
        pub fn logic_definitions() -> Vec<LogicDefinition> {
            #[allow(unused_mut)]
            let mut out = Vec::new();
            $(
                #[cfg(any(feature = "codegen-all", $gate))]
                {
                    capture::model!(out, $module);
                    $($(capture::model!(out, $module, $child);)+)?
                }
            )+
            out
        }
    };
}

model_catalog! {
    allocation => feature = "resource-models",
    geometry => feature = "value-models",
    resource {com, handles, overlapped} => feature = "resource-models",
    streams => feature = "winrt-stream-models",
    synchronization => feature = "resource-models",
    utf8 => any(feature = "globalization", feature = "proof-text"),
    value => feature = "value-models",
    wide => any(
        feature = "globalization",
        feature = "proof-text",
        feature = "storage-filesystem",
        feature = "system-information",
        feature = "system-environment"
    ),
}

// Each catalog entry is enabled independently. Ordinary builds omit the entire module.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
mod flags;

#[cfg(feature = "codegen")]
pub use flags::{FlagDeclaration, flag_declarations};

#[cfg(all(windows, creusot))]
mod handles;
