//! Exercise original bindings under both ordinary Cargo and the verifier.
#[cfg(creusot)]
use creusot_std::prelude::*;
use windows::Win32::{
    Foundation::DUPLICATE_HANDLE_OPTIONS,
    Globalization::{
        CP_UTF8, LCIDToLocaleName, LOCALE_USER_DEFAULT, MB_ERR_INVALID_CHARS, MultiByteToWideChar,
    },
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
#[cfg_attr(creusot, requires(src@.len() > 0 && src@.len() <= i32::MAX@))]
#[cfg_attr(creusot, ensures(0 <= result@ && result@ <= src@.len()))]
#[cfg_attr(creusot, ensures(windows_creusot::models::utf8::strict_count(src, None, result@)))]
pub fn utf8(src: &[u8]) -> i32 {
    // SAFETY: explicit counted slice and a null, zero-capacity query buffer.
    // The bound is required even in the ordinary build.
    if src.is_empty() || src.len() > i32::MAX as usize {
        return 0;
    }
    unsafe { MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, src, None) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_locale"))]
#[cfg_attr(creusot, ensures(0 < result@ && result@ <= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@))]
pub fn locale() -> i32 {
    // SAFETY: null, zero-capacity query for the default user locale.
    unsafe { LCIDToLocaleName(LOCALE_USER_DEFAULT, None, 0) }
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

// These are ordinary client calculations. Their postconditions rely on imported
// facts about the original Windows calls, with no verifier-only runtime branches.
#[cfg_attr(not(creusot), unsafe(export_name = "consumer_sid_bytes"))]
#[cfg_attr(creusot, requires(count@ <= windows::Win32::System::SystemServices::SID_MAX_SUB_AUTHORITIES@))]
#[cfg_attr(creusot, ensures(result@ <= windows::Win32::Security::SECURITY_MAX_SID_SIZE@ && result@ % 4 == 0))]
pub fn sid_bytes(count: u8) -> u32 {
    if u32::from(count) > windows::Win32::System::SystemServices::SID_MAX_SUB_AUTHORITIES {
        return 0;
    }
    unsafe { windows::Win32::Security::GetSidLengthRequired(count) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_ascii_round_trip"))]
#[cfg_attr(creusot, requires(97 <= c@ && c@ <= 122))]
#[cfg_attr(creusot, ensures(result == c))]
pub fn ascii_round_trip(c: i32) -> i32 {
    use windows::Win32::Globalization::{u_tolower, u_toupper};
    if c < 97 || c > 122 {
        return c;
    }
    unsafe { u_tolower(u_toupper(c)) }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_processor"))]
#[cfg_attr(creusot, ensures(result@ < windows::Win32::System::SystemServices::MAXIMUM_PROCESSORS@))]
pub fn processor() -> u32 {
    unsafe { windows::Win32::System::Threading::GetCurrentProcessorNumber() }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_drives"))]
#[cfg_attr(creusot, ensures(result@ < 67108864))]
pub fn drives() -> u32 {
    unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_hour"))]
#[cfg_attr(creusot, ensures(result@ < 24))]
pub fn hour() -> u16 {
    unsafe { windows::Win32::System::SystemInformation::GetSystemTime() }.wHour
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_status_code"))]
#[cfg_attr(creusot, ensures(result@ == windows::Win32::Foundation::ERROR_ACCESS_DENIED.0@))]
pub fn status_code() -> u32 {
    unsafe {
        windows::Win32::Foundation::RtlNtStatusToDosError(
            windows::Win32::Foundation::STATUS_ACCESS_DENIED,
        )
    }
}

#[cfg_attr(not(creusot), unsafe(export_name = "consumer_conversion"))]
#[cfg_attr(creusot, ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < i16::MIN@ || x@ > i16::MAX@ }))]
pub fn conversion(x: i32) -> windows::core::Result<i16> {
    unsafe { windows::Win32::System::Ole::VarI2FromI4(x) }
}
