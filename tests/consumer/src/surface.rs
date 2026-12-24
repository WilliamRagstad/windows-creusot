//! Exercise original bindings under both ordinary Cargo and the verifier.
#[cfg(creusot)]
use creusot_std::prelude::*;
use windows::Win32::{
    Foundation::DUPLICATE_HANDLE_OPTIONS,
    Globalization::{LCIDToLocaleName, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar},
    Networking::WinSock::{htonl, htons, ntohl, ntohs},
};
use windows::core::HRESULT;

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_flags"))]
#[cfg_attr(creusot, ensures(result == ((a.0 & b.0) == b.0)))]
pub fn flags(a: DUPLICATE_HANDLE_OPTIONS, b: DUPLICATE_HANDLE_OPTIONS) -> bool {
    a.contains(b)
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_status"))]
#[cfg_attr(creusot, ensures(result == (hr.0@ >= 0)))]
pub fn status(hr: HRESULT) -> bool {
    hr.is_ok()
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_utf8"))]
#[cfg_attr(creusot, requires(src@.len() > 0 && src@.len() <= 2147483647))]
#[cfg_attr(creusot, ensures(0 <= result@ && result@ <= src@.len()))]
pub fn utf8(src: &[u8]) -> i32 {
    // SAFETY: explicit counted slice and a null, zero-capacity query buffer.
    // The bound is required even in the ordinary build.
    if src.is_empty() || src.len() > i32::MAX as usize {
        return 0;
    }
    unsafe { MultiByteToWideChar(65001, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(8), src, None) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_locale"))]
#[cfg_attr(creusot, ensures(0 <= result@ && result@ <= 85))]
pub fn locale() -> i32 {
    // SAFETY: null, zero-capacity query for the default user locale.
    unsafe { LCIDToLocaleName(1024, None, 0) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_short"))]
#[cfg_attr(creusot, ensures(result == n))]
pub fn short(n: u16) -> u16 {
    // SAFETY: byte-order conversions accept any word, without a socket.
    unsafe { ntohs(htons(n)) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_long"))]
#[cfg_attr(creusot, ensures(result == n))]
pub fn long(n: u32) -> u32 {
    // SAFETY: same scalar-only rules as the two-byte operations.
    let net = unsafe { htonl(n) };
    // Split the two words into base-256 digits. Each assertion is a proof
    // obligation. The verifier erases the entire block from normal builds.
    #[cfg(creusot)]
    {
        proof_assert!(n@ == (n@ / 256) * 256 + n@ % 256);
        proof_assert!(n@ == (n@ / 65536) * 65536 + n@ % 65536);
        proof_assert!(n@ == (n@ / 16777216) * 16777216 + n@ % 16777216);
        proof_assert!(0 <= n@ % 256 && n@ % 256 < 256);
        proof_assert!(0 <= (n@ / 256) % 256 && (n@ / 256) % 256 < 256);
        proof_assert!(0 <= (n@ / 65536) % 256 && (n@ / 65536) % 256 < 256);
        proof_assert!(n@ / 256 == (n@ / 65536) * 256 + (n@ / 256) % 256);
        proof_assert!(n@ / 65536 == (n@ / 16777216) * 256 + (n@ / 65536) % 256);
        proof_assert!(0 <= n@ / 16777216 && n@ / 16777216 < 256);

        proof_assert!(net@ == (net@ / 256) * 256 + net@ % 256);
        proof_assert!(net@ == (net@ / 65536) * 65536 + net@ % 65536);
        proof_assert!(net@ == (net@ / 16777216) * 16777216 + net@ % 16777216);
        proof_assert!(net@ / 256 == (n@ % 256) * 65536
            + ((n@ / 256) % 256) * 256 + (n@ / 65536) % 256);
        proof_assert!(net@ % 256 == n@ / 16777216);
        proof_assert!(net@ / 65536 == (n@ % 256) * 256 + (n@ / 256) % 256);
        proof_assert!((net@ / 256) % 256 == (n@ / 65536) % 256);
        proof_assert!(net@ / 16777216 == n@ % 256);
        proof_assert!((net@ / 65536) % 256 == (n@ / 256) % 256);
    }
    unsafe { ntohl(net) }
}
