#![cfg(windows)]
#![cfg_attr(creusot, deny(creusot::contractless_external_function))]

#[cfg(feature = "contracts")]
use creusot_std::prelude::*;
use windows::Win32::System::WindowsProgramming::MulDiv;
#[cfg(feature = "verify")]
use windows_creusot as _;

// Stable symbol for comparing the two release objects. Both builds call
// Microsoft's binding directly, with identical arguments.
#[cfg_attr(not(creusot), unsafe(export_name = "consumer_identity"))]
#[cfg_attr(feature = "contracts", requires(x@ > i32::MIN@))]
#[cfg_attr(feature = "contracts", ensures(result@ == x@))]
pub fn identity(x: i32) -> i32 {
    // SAFETY: MulDiv is a scalar operation with a nonzero denominator.
    unsafe { MulDiv(x, 2, 2) }
}

#[cfg(all(creusot, feature = "models"))]
pub mod models {
    use creusot_std::prelude::*;
    use windows::core::{BOOL, HRESULT, NTSTATUS, WIN32_ERROR};
    use windows_creusot::models::{resource, value};

    #[ensures(result == value::succeeded(hr))]
    pub fn success(hr: HRESULT) -> bool {
        hr.is_ok()
    }

    #[ensures(result == value::bool_true(b))]
    pub fn truth(b: BOOL) -> bool {
        b.as_bool()
    }

    #[ensures(result == (value::nt_success(s) && value::is_error_success(e)))]
    pub fn both_ok(s: NTSTATUS, e: WIN32_ERROR) -> bool {
        s.is_ok() && e.is_ok()
    }

    #[ensures(result == (value::failed(h) || !value::nt_success(s) || !value::is_error_success(e)))]
    pub fn any_error(h: HRESULT, s: NTSTATUS, e: WIN32_ERROR) -> bool {
        h.is_err() || s.is_err() || e.is_err()
    }

    #[logic]
    #[requires(resource::within(n, offset, length))]
    #[ensures(offset + length <= n)]
    pub fn safe_end(n: Int, offset: Int, length: Int) {}
}

#[cfg(feature = "surface")]
pub mod surface;

#[cfg(all(creusot, feature = "models"))]
pub mod histories;

#[cfg(all(creusot, feature = "complete"))]
pub mod winrt;

#[cfg(all(creusot, feature = "projection"))]
pub mod projection;

#[cfg(all(creusot, feature = "async-history"))]
pub mod winrt_async;

#[cfg(all(creusot, any(feature = "call-domains", feature = "driver-domains")))]
pub mod domains;

/// Environment evidence is explicit. No fixed policy is assumed globally.
#[cfg(all(creusot, feature = "complete"))]
#[requires(windows_creusot::projection::fixed_ceip_environment() == Some((consent, available)))]
#[ensures((result.0@ != 0) == (consent && available))]
pub fn ceip_for_policy(consent: bool, available: bool) -> windows::core::BOOL {
    unsafe { windows::Win32::System::Diagnostics::Ceip::CeipIsOptedIn() }
}
