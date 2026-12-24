//! External specifications for the Windows bindings.
//! The optional codegen feature also exposes their tokens to the test compiler.

#[cfg(windows)]
use creusot_std::prelude::*;
#[cfg(windows)]
#[allow(unused_imports)]
use windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS;

// Resolve extern_spec! to Creusot on the Windows target.
#[cfg(windows)]
include!("contracts.rs");

/// Return the body of the native extern_spec! block for host-side code generation.
///
/// The local macro is scoped to this function. Enabling codegen on a Windows
/// host leaves Creusot's expansion above intact.
#[cfg(feature = "codegen")]
pub fn declarations() -> proc_macro2::TokenStream {
    macro_rules! extern_spec {
        ($($body:tt)*) => { quote::quote! { $($body)* } };
    }
    include!("contracts.rs")
}
