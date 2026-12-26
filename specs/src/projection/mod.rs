//! Facts about the locked Rust projection. These are deliberately independent
//! of success guarantees, OS availability and the caller's right to make a call.
#![allow(non_snake_case, unused_imports, unused_macros)]
pub mod ownership;

use crate::winrt_error::code;
use creusot_std::prelude::*;
use windows::core::Result as WinResult;

/// HRESULT::ok or map. Only a failed HRESULT can reach Err.
#[logic(open)]
pub fn hresult<T>(outcome: WinResult<T>) -> bool {
    pearlite! { match outcome { Ok(_) => true, Err(e) => code(e).0@ < 0 } }
}

/// HRESULT::and_then followed by from_abi can also reject a null pointer
/// on success. Error::empty().code() is S_OK in the pinned projection.
#[logic(open)]
pub fn interface<T>(outcome: WinResult<T>) -> bool {
    pearlite! { match outcome { Ok(_) => true, Err(e) => code(e).0@ <= 0 } }
}

/// BOOL::ok calls Error::from_thread on FALSE. The projection preserves
/// zero and negative codes, mapping positive codes to a failed HRESULT.
#[logic(open)]
pub fn last_error<T>(outcome: WinResult<T>) -> bool {
    pearlite! { match outcome { Ok(_) => true, Err(e) => code(e).0@ <= 0 } }
}

/// A direct from_abi call performs only the null check.
#[logic(open)]
pub fn nullable<T>(outcome: WinResult<T>) -> bool {
    pearlite! { match outcome { Ok(_) => true, Err(e) => code(e).0@ == 0 } }
}

// A copy has the same logical representation. For an interface this is
// the same reference after AddRef, not a second independent object.
macro_rules! copy_value {
    ($name:ident) => {
        creusot_std::prelude::extern_spec! {
            impl core::clone::Clone for $name {
                #[ensures(result == *self)]
                fn clone(&self) -> Self;
            }
        }
    };
}

macro_rules! scalar {
    ($name:ident) => {
        copy_value!($name);
        creusot_std::prelude::extern_spec! {
            impl core::default::Default for $name {
                #[ensures(result.0@ == 0)]
                fn default() -> Self;
            }
        }
    };
}

macro_rules! pointer {
    ($name:ident) => {
        copy_value!($name);
        creusot_std::prelude::extern_spec! {
            impl core::default::Default for $name {
                #[ensures(result.0.is_null_logic())]
                fn default() -> Self;
            }
        }
    };
}

macro_rules! members {
    ($owner:ident { $($mode:ident [$($decl:tt)*])* }) => {
        creusot_std::prelude::extern_spec! {
            impl $owner {
                $(
                    #[ensures(crate::projection::$mode(result))]
                    $($decl)*;
                )*
            }
        }
    };
}

include!("catalog.rs");

// Free calls the type's closer for a non-sentinel value and discards the
// status. The binding does not clear the wrapper. Its unsafe ownership and
// lifetime requirements remain the caller's responsibility.
macro_rules! release {
    ($ty:path) => {
        extern_spec! {
            impl windows::core::Free for $ty {
                #[ensures(^self == *self)]
                unsafe fn free(&mut self);
            }
        }
    };
}

/// Membership in the set of locally declared integer constants. A named
/// value can be reserved. Unnamed values can be legitimate flag combinations.
pub mod known {
    include!("values.rs");
}

/// The closure stored at construction by a windows-core DelegateBox.
/// A foreign delegate need not contain a Rust closure of type F. This is
/// a ghost view of the captured value, without any right to call it.
#[logic(opaque)]
pub fn captured<D, F>(_delegate: D) -> Option<F> {
    dead
}

/// ScopedHeap stores a borrowed implementation. The view records the
/// initial value, while ScopedInterface's lifetime enforces the borrow.
#[logic(opaque)]
pub fn borrowed<I, T>(_scope: I) -> Option<T> {
    dead
}

/// A caller-supplied assumption for a fixed observation interval.
/// Some((consent, available)) means both facts hold with these values
/// throughout verification. None permits arbitrary changes between calls.
#[cfg(feature = "projection-Win32_System_Diagnostics_Ceip")]
#[logic(opaque)]
pub fn fixed_ceip_environment() -> Option<(bool, bool)> {
    dead
}
