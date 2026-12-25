//! T1 projections and T2 relations over the unmodified Windows value types.
//! Every predicate describes an explicit property. None is a type invariant.
use creusot_std::prelude::*;
use windows::{
    Win32::{
        Foundation::{
            COLORREF, DEVPROPKEY, FILETIME, LPARAM, LRESULT, LUID, POINT, POINTL, POINTS,
            PROPERTYKEY, RECT, RECTL, SIZE, SYSTEMTIME, VARIANT_BOOL, VARIANT_FALSE, VARIANT_TRUE,
            WPARAM,
        },
        Globalization::{
            COMPARESTRING_RESULT, CPINFO, CPINFOEXA, CPINFOEXW, GOFFSET,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS, U_MILLIS_PER_DAY, U_MILLIS_PER_HOUR,
            U_MILLIS_PER_MINUTE, U_MILLIS_PER_SECOND,
        },
        System::{
            SystemInformation::{
                CACHE_DESCRIPTOR, MEMORYSTATUS, MEMORYSTATUSEX, OSVERSIONINFOEXW, OSVERSIONINFOW,
                SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION,
            },
            Time::{DYNAMIC_TIME_ZONE_INFORMATION, TIME_ZONE_INFORMATION},
        },
    },
    core::{BOOL, GUID, HRESULT, NTSTATUS, WIN32_ERROR},
};

// Status values

/// Ordinary Win32 BOOL truthiness. A function may define additional sentinels.
#[logic(open)]
pub fn bool_true(value: BOOL) -> bool {
    pearlite! { value.0@ != 0 }
}

#[logic(open)]
pub fn variant_bool_canonical(value: VARIANT_BOOL) -> bool {
    pearlite! { value == VARIANT_FALSE || value == VARIANT_TRUE }
}

#[logic(open)]
pub fn variant_true(value: VARIANT_BOOL) -> bool {
    pearlite! { value == VARIANT_TRUE }
}

/// The signed test includes nonzero success codes such as S_FALSE.
#[logic(open)]
pub fn succeeded(hr: HRESULT) -> bool {
    pearlite! { hr.0@ >= 0 }
}

#[logic(open)]
pub fn failed(hr: HRESULT) -> bool {
    pearlite! { !succeeded(hr) }
}

/// Interpret the bits of a signed 32-bit value as an unsigned integer.
#[logic(open)]
pub fn unsigned_word(x: i32) -> Int {
    pearlite! { if x@ < 0 { x@ + (u32::MAX@ + 1) } else { x@ } }
}

#[logic(open)]
pub fn hresult_code(hr: HRESULT) -> Int {
    pearlite! { unsigned_word(hr.0) % (u16::MAX@ + 1) }
}

#[logic(open)]
pub fn nt_success(status: NTSTATUS) -> bool {
    pearlite! { status.0@ >= 0 }
}

/// The two most significant bits encode success, informational, warning or error.
#[logic(open)]
pub fn nt_severity(status: NTSTATUS) -> Int {
    pearlite! { unsigned_word(status.0) / ((u32::MAX@ + 1) / 4) }
}

#[logic(open)]
pub fn is_error_success(status: WIN32_ERROR) -> bool {
    pearlite! { status.0@ == 0 }
}

// Identity and scalar storage

#[logic(open)]
pub fn same_guid(a: GUID, b: GUID) -> bool {
    pearlite! {
        a.data1 == b.data1 && a.data2 == b.data2 &&
        a.data3 == b.data3 && a.data4 == b.data4
    }
}

#[logic(open)]
pub fn same_property(a: PROPERTYKEY, b: PROPERTYKEY) -> bool {
    pearlite! { same_guid(a.fmtid, b.fmtid) && a.pid == b.pid }
}

/// Compare the fields only. Device and shell property domains can differ.
#[logic(open)]
pub fn same_key_fields(device: DEVPROPKEY, property: PROPERTYKEY) -> bool {
    pearlite! { same_guid(device.fmtid, property.fmtid) && device.pid == property.pid }
}

/// Concatenate the two words without sign extension or an ordering assumption.
#[logic(open)]
pub fn luid_bits(id: LUID) -> Int {
    pearlite! { unsigned_word(id.HighPart) * (u32::MAX@ + 1) + id.LowPart@ }
}

#[logic(open)]
pub fn rgb_components(c: COLORREF) -> (Int, Int, Int) {
    pearlite! { (c.0@ % 256, (c.0@ / 256) % 256, (c.0@ / 65536) % 256) }
}

/// True when the high byte is zero. Palette encodings are outside this subset.
#[logic(open)]
pub fn direct_rgb(c: COLORREF) -> bool {
    pearlite! { c.0@ < 16777216 }
}

/// Preserve the signedness and pointer width of the platform's message fields.
#[logic(open)]
pub fn message_words(w: WPARAM, l: LPARAM) -> (Int, Int) {
    pearlite! { (w.0@, l.0@) }
}

#[logic(open)]
pub fn message_result(r: LRESULT) -> Int {
    pearlite! { r.0@ }
}

// Geometry

/// Signed differences in unbounded mathematical integers.
#[logic(open)]
pub fn rect_width(r: RECT) -> Int {
    pearlite! { r.right@ - r.left@ }
}

#[logic(open)]
pub fn rect_height(r: RECT) -> Int {
    pearlite! { r.bottom@ - r.top@ }
}

#[logic(open)]
pub fn rect_nonempty(r: RECT) -> bool {
    pearlite! { rect_width(r) > 0 && rect_height(r) > 0 }
}

/// Left and top inclusive, right and bottom exclusive.
#[logic(open)]
pub fn contains_point(r: RECT, p: POINT) -> bool {
    pearlite! {
        r.left@ <= p.x@ && p.x@ < r.right@ &&
        r.top@ <= p.y@ && p.y@ < r.bottom@
    }
}

#[logic]
#[requires(contains_point(r, p))]
#[ensures(rect_nonempty(r))]
pub fn contains_implies_nonempty(r: RECT, p: POINT) {}

/// Preserve orientation, including negative dimensions.
#[logic(open)]
pub fn same_extent(r: RECT, s: SIZE) -> bool {
    pearlite! { rect_width(r) == s.cx@ && rect_height(r) == s.cy@ }
}

#[logic(open)]
pub fn same_edges(r: RECT, other: RECTL) -> bool {
    pearlite! {
        r.left == other.left && r.top == other.top &&
        r.right == other.right && r.bottom == other.bottom
    }
}

#[logic(open)]
pub fn same_position(p: POINT, other: POINTL) -> bool {
    pearlite! { p.x == other.x && p.y == other.y }
}

#[logic(open)]
pub fn same_short_position(p: POINT, short: POINTS) -> bool {
    pearlite! { p.x@ == short.x@ && p.y@ == short.y@ }
}

#[logic(open)]
pub fn glyph_displacement(offset: GOFFSET) -> (Int, Int) {
    pearlite! { (offset.du@, offset.dv@) }
}

// Time

/// Raw count. Some APIs reserve particular bit patterns as sentinels.
#[logic(open)]
pub fn filetime_ticks(t: FILETIME) -> Int {
    pearlite! { t.dwHighDateTime@ * (u32::MAX@ + 1) + t.dwLowDateTime@ }
}

#[logic]
#[ensures(0 <= filetime_ticks(t) && filetime_ticks(t) <= u64::MAX@)]
pub fn filetime_bounds(t: FILETIME) {}

#[logic(open)]
pub fn leap_year(year: Int) -> bool {
    pearlite! { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
}

/// Zero for a month outside 1 through 12.
#[logic(open)]
pub fn days_in_month(year: Int, month: Int) -> Int {
    pearlite! {
        if month < 1 || month > 12 { 0 }
        else if month == 2 { if leap_year(year) { 29 } else { 28 } }
        else if month == 4 || month == 6 || month == 9 || month == 11 { 30 }
        else { 31 }
    }
}

/// Absolute Gregorian date, ignoring wDayOfWeek. Recurring transition rules use a different encoding.
#[logic(open)]
pub fn calendar_date(t: SYSTEMTIME) -> bool {
    pearlite! {
        1601 <= t.wYear@ && t.wYear@ <= 30827 &&
        1 <= t.wDay@ && t.wDay@ <= days_in_month(t.wYear@, t.wMonth@)
    }
}

/// Conventional civil time excluding leap seconds.
#[logic(open)]
pub fn ordinary_clock(t: SYSTEMTIME) -> bool {
    pearlite! {
        t.wHour@ < 24 && t.wMinute@ < 60 && t.wSecond@ < 60 && t.wMilliseconds@ < U_MILLIS_PER_SECOND@
    }
}

#[logic(open)]
pub fn ordinary_systemtime(t: SYSTEMTIME) -> bool {
    pearlite! { calendar_date(t) && ordinary_clock(t) }
}

#[logic(open)]
pub fn milliseconds_of_day(t: SYSTEMTIME) -> Int {
    pearlite! {
        t.wHour@ * U_MILLIS_PER_HOUR@ + t.wMinute@ * U_MILLIS_PER_MINUTE@
            + t.wSecond@ * U_MILLIS_PER_SECOND@ + t.wMilliseconds@
    }
}

#[logic]
#[requires(ordinary_clock(t))]
#[ensures(0 <= milliseconds_of_day(t) && milliseconds_of_day(t) < U_MILLIS_PER_DAY@)]
pub fn clock_bounds(t: SYSTEMTIME) {}

/// Minutes to add to local time to obtain UTC, assuming a well-formed rule pair.
/// The caller determines whether the daylight rule applies on the given date.
#[logic(open)]
pub fn bias_minutes(t: TIME_ZONE_INFORMATION, daylight: bool) -> Int {
    pearlite! {
        if t.StandardDate.wMonth@ == 0 || t.DaylightDate.wMonth@ == 0 { t.Bias@ }
        else if daylight { t.Bias@ + t.DaylightBias@ }
        else { t.Bias@ + t.StandardBias@ }
    }
}

/// Compare explicit bias fields only, independent of transition dates and names.
#[logic(open)]
pub fn same_bias_fields(a: DYNAMIC_TIME_ZONE_INFORMATION, b: TIME_ZONE_INFORMATION) -> bool {
    pearlite! {
        a.Bias == b.Bias && a.StandardBias == b.StandardBias && a.DaylightBias == b.DaylightBias
    }
}

// Globalization

#[logic(open)]
pub fn utf8_decode_flags(flags: MULTI_BYTE_TO_WIDE_CHAR_FLAGS) -> bool {
    pearlite! { flags.0@ == 0 || flags.0@ == 8 }
}

#[logic(open)]
pub fn comparison_succeeded(result_code: COMPARESTRING_RESULT) -> bool {
    pearlite! { 1 <= result_code.0@ && result_code.0@ <= 3 }
}

#[logic(open)]
#[requires(comparison_succeeded(result_code))]
pub fn comparison_sign(result_code: COMPARESTRING_RESULT) -> Int {
    pearlite! { result_code.0@ - 2 }
}

/// Nominal product of the reported width and character count.
/// Stateful encodings and conversion options require separate output-size arguments.
#[logic(open)]
#[requires(characters >= 0)]
pub fn nominal_encoded_bytes(cp: CPINFO, characters: Int) -> Int {
    pearlite! { characters * cp.MaxCharSize@ }
}

/// Agreement on code page and character width, independent of localized names.
#[logic(open)]
pub fn same_code_page_fields(a: CPINFOEXA, w: CPINFOEXW) -> bool {
    pearlite! { a.CodePage == w.CodePage && a.MaxCharSize == w.MaxCharSize }
}

// System information

#[logic(open)]
pub fn physical_snapshot_ordered(m: MEMORYSTATUSEX) -> bool {
    pearlite! { m.ullAvailPhys@ <= m.ullTotalPhys@ }
}

#[logic(open)]
pub fn unavailable_physical_bytes(m: MEMORYSTATUSEX) -> Int {
    pearlite! { m.ullTotalPhys@ - m.ullAvailPhys@ }
}

#[logic]
#[requires(physical_snapshot_ordered(m))]
#[ensures(0 <= unavailable_physical_bytes(m) && unavailable_physical_bytes(m) <= m.ullTotalPhys@)]
pub fn physical_snapshot_bounds(m: MEMORYSTATUSEX) {}

/// Compare reported memory loads without assuming matching snapshots or widths.
#[logic(open)]
pub fn same_memory_load(old: MEMORYSTATUS, extended: MEMORYSTATUSEX) -> bool {
    pearlite! { old.dwMemoryLoad == extended.dwMemoryLoad }
}

/// Compare reported build identities without assuming what the manifest exposes.
#[logic(open)]
pub fn same_build(a: OSVERSIONINFOW, b: OSVERSIONINFOEXW) -> bool {
    pearlite! {
        a.dwMajorVersion == b.dwMajorVersion && a.dwMinorVersion == b.dwMinorVersion &&
        a.dwBuildNumber == b.dwBuildNumber
    }
}

#[logic(open)]
pub fn cache_whole_lines(c: CACHE_DESCRIPTOR) -> bool {
    pearlite! { c.LineSize@ > 0 && c.Size@ % c.LineSize@ == 0 }
}

#[logic(open)]
pub fn processor_cycles(t: SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION) -> Int {
    pearlite! { t.CycleTime@ }
}

// These are properties of the Rust methods themselves. Callers need no adapter.
extern_spec! {
    impl BOOL {
        #[ensures(result == bool_true(self))]
        fn as_bool(self) -> bool;
    }
    impl HRESULT {
        #[ensures(result == succeeded(self))]
        fn is_ok(self) -> bool;

        #[ensures(result == failed(self))]
        fn is_err(self) -> bool;
    }
    impl NTSTATUS {
        #[ensures(result == nt_success(self))]
        fn is_ok(self) -> bool;

        #[ensures(result == !nt_success(self))]
        fn is_err(self) -> bool;
    }
    impl WIN32_ERROR {
        #[ensures(result == is_error_success(self))]
        fn is_ok(self) -> bool;

        #[ensures(result == !is_error_success(self))]
        fn is_err(self) -> bool;
    }
}
