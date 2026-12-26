//! Strict callers of the opt-in projection contracts.
use creusot_std::prelude::*;
use windows::{
    Data::Json::{IJsonValue, JsonArray, JsonValueType},
    Wdk::Foundation::OBJECT_INFORMATION_CLASS,
    Win32::Foundation::{FILETIME, HANDLE},
    core::Result as WinResult,
};
use windows_creusot::winrt_error::code;

#[ensures(result.0@ == 0)]
pub fn default_tag() -> JsonValueType {
    JsonValueType::default()
}

#[ensures(result.0@ == 0)]
pub fn default_object_class() -> OBJECT_INFORMATION_CLASS {
    OBJECT_INFORMATION_CLASS::default()
}

#[ensures(result == *t)]
pub fn copy_time(t: &FILETIME) -> FILETIME {
    t.clone()
}

#[ensures(result == *h)]
pub fn duplicate_bits(h: &HANDLE) -> HANDLE {
    h.clone()
}

#[ensures(match result { Ok(_) => true, Err(e) => code(e).0@ < 0 })]
pub fn tag(value: &IJsonValue) -> WinResult<JsonValueType> {
    value.ValueType()
}

#[ensures(match result { Ok(_) => true, Err(e) => code(e).0@ <= 0 })]
pub fn array(value: &IJsonValue) -> WinResult<JsonArray> {
    value.GetArray()
}

#[requires((*items)@.len() <= u32::MAX@)]
#[ensures(match result { Ok(n) => n@ <= (*items)@.len(), Err(e) => code(e).0@ < 0 })]
pub fn get_many(array: &JsonArray, start: u32, items: &mut [Option<IJsonValue>]) -> WinResult<u32> {
    array.GetMany(start, items)
}

#[ensures(windows_creusot::projection::known::Data_Json::named_JsonValueType(result))]
pub fn named_default() -> JsonValueType {
    JsonValueType::default()
}

/// The caller must own a closable kernel handle. The retained bits are
/// evidence about the wrapper only, never permission to close it again.
#[ensures(^h == *h)]
pub unsafe fn release_bits(h: &mut HANDLE) {
    unsafe { windows::core::Free::free(h) }
}

/// The caller supplies a handle suitable for inspection and writable storage.
#[cfg(target_arch = "x86_64")]
#[requires(!flags.is_null_logic())]
#[ensures(match result { Ok(_) => true, Err(e) => code(e).0@ <= 0 })]
pub unsafe fn handle_flags(h: HANDLE, flags: *mut u32) -> WinResult<()> {
    unsafe { windows::Win32::Foundation::GetHandleInformation(h, flags) }
}

#[cfg(target_arch = "x86_64")]
use creusot_std::std::ptr::PointerExt;

#[cfg(target_arch = "x86_64")]
#[requires(match input { Some(s) => (*s)@.len() <= u32::MAX@, None => true })]
pub fn alloc_string(input: Option<&[u16]>) -> windows::core::BSTR {
    unsafe { windows::Win32::Foundation::SysAllocStringLen(input) }
}

use windows::Foundation::{DeferralCompletedHandler, IReferenceArray};
use windows_creusot::projection::{captured, known::Win32_Foundation::free_HANDLE, ownership::*};

#[ensures(captured(result) == Some(f))]
pub fn capture_handler<F: Fn() -> WinResult<()> + Send + Sync + 'static>(
    f: F,
) -> DeferralCompletedHandler {
    DeferralCompletedHandler::new(f)
}

#[ensures(match result { Ok(_) => true, Err(e) => code(e).0@ < 0 })]
pub fn generic_getter(a: &IReferenceArray<u32>) -> WinResult<bool> {
    a.IsNumericScalar()
}

#[logic(open)]
#[requires(free_HANDLE(a, b))]
#[requires(!a.wrapper.0.is_null_logic() && a.wrapper.0.addr_logic() != usize::MAX)]
#[ensures(!allowed(b) && a.wrapper == b.wrapper)]
pub fn spent(a: Ticket<HANDLE>, b: Ticket<HANDLE>) {}
