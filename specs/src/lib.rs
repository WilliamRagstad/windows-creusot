//! External specifications for Microsoft's windows crate.
//! Enable only the domains used by the downstream Creusot build.

#![recursion_limit = "512"]
#[cfg(windows)]
#[allow(unused_imports)]
use creusot_std::prelude::*;
#[cfg(all(windows, feature = "globalization"))]
#[allow(unused_imports)]
use windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS;
#[cfg(all(windows, feature = "foundation-status"))]
#[allow(unused_imports)]
use windows::core::NTSTATUS;

// Fold a dotted Rust path from the leaf outwards, preserving the original
// declaration tokens for both Creusot and the independent test compiler.
#[cfg(any(windows, feature = "codegen"))]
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

macro_rules! catalog {
    ($($feature:literal => $source:literal),* $(,)?) => {
        $(
            #[cfg(all(windows, feature = $feature))]
            include!($source);
        )*

        /// Return the enabled contracts without loading any native library.
        #[cfg(feature = "codegen")]
        pub fn declarations() -> proc_macro2::TokenStream {
            #[allow(unused_imports)]
            use capture::tokens as extern_spec;
            #[allow(unused_mut)]
            let mut out = proc_macro2::TokenStream::new();
            $(
                #[cfg(feature = $feature)]
                out.extend(include!($source));
            )*
            out
        }
    };
}

catalog! {
    "network-management-iphelper" => "windows/Win32/NetworkManagement/IpHelper/index.rs",
    "foundation-status" => "windows/Win32/Foundation/status.rs",
    "security" => "windows/Win32/Security/sid.rs",
    "globalization" => "windows/Win32/Globalization/availability.rs",
    "globalization" => "windows/Win32/Globalization/locales.rs",
    "globalization" => "windows/Win32/Globalization/unicode.rs",
    "system-threading" => "windows/Win32/System/Threading/processors.rs",
    "system-environment" => "windows/Win32/System/Environment/directories.rs",
    "system-information" => "windows/Win32/System/SystemInformation/directories.rs",
    "storage-filesystem" => "windows/Win32/Storage/FileSystem/directories.rs",
    "networking-winsock" => "windows/Win32/Networking/WinSock/byte_order.rs",
    "globalization" => "windows/Win32/Globalization/conversion.rs",
    "system-windows-programming" => "windows/Win32/System/WindowsProgramming/arithmetic.rs",
}

/// Verification-only projections and resource relations over the original bindings.
#[cfg(all(
    windows,
    creusot,
    any(feature = "value-models", feature = "resource-models")
))]
pub mod models {
    #[cfg(feature = "value-models")]
    pub mod geometry;
    #[cfg(feature = "resource-models")]
    pub mod resource;
    #[cfg(feature = "value-models")]
    pub mod value;
}

// Each catalog entry is enabled independently. Ordinary builds omit the entire module.
#[cfg(any(all(windows, creusot), feature = "codegen"))]
mod flags;

#[cfg(feature = "codegen")]
pub use flags::flag_declarations;

#[cfg(all(windows, creusot))]
mod external;

/// Scalar OLE Automation contracts for the Windows test build.
#[cfg(feature = "codegen")]
pub fn automation_declarations() -> proc_macro2::TokenStream {
    use capture::tokens as extern_spec;
    include!("external/com/automation.rs")
}

#[cfg(all(windows, creusot))]
mod handles;
