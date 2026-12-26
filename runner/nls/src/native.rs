use super::{checked, search_index};
use windows::{
    Win32::{
        Foundation::{LPARAM, SYSTEMTIME},
        Globalization::*,
    },
    core::{PCSTR, PCWSTR, PSTR, PWSTR, s, w},
};

// The exact symbol we invoke is the trace key. The parent only accepts traces
// after all assertions pass and the process terminates normally.
//
// SAFETY: input slices are short, initialized, and nonempty. C strings come
// from static literals. All output pointers refer to disjoint live allocations
// sized for the supplied capacity. No callback or asynchronous operation is used.
macro_rules! call {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        let answer = unsafe { $name($($arg),*) };
        println!("NLS\t{}", stringify!($name));
        answer
    }};
}

const US: u32 = 0x0409;
const US_NAME: PCWSTR = w!("en-US");

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn comparisons() {
    for (a, b, order) in [
        ("a", "a", CSTR_EQUAL),
        ("a", "aa", CSTR_LESS_THAN),
        ("aa", "a", CSTR_GREATER_THAN),
        ("abc", "xyz", CSTR_LESS_THAN),
    ] {
        let bytes = |s: &str| s.bytes().map(|b| b as i8).collect::<Vec<_>>();
        let x = wide(a);
        let y = wide(b);
        assert_eq!(call!(CompareStringA(US, 0, &bytes(a), &bytes(b))), order);
        assert_eq!(call!(CompareStringW(US, 0, &x, &y)), order);
        assert_eq!(
            call!(CompareStringEx(
                US_NAME,
                COMPARE_STRING_FLAGS(0),
                &x,
                &y,
                None,
                None,
                None
            )),
            order
        );
        assert_eq!(call!(CompareStringOrdinal(&x, &y, false)), order);
    }
    assert_eq!(
        call!(CompareStringOrdinal(&wide("Ab"), &wide("ab"), true)),
        CSTR_EQUAL
    );
    for (source, value) in [
        ("ababa", "aba"),
        ("abcd", "bc"),
        ("abcd", "z"),
        ("ab", "abc"),
    ] {
        let src = wide(source);
        let needle = wide(value);
        for direction in [FIND_FROMSTART, FIND_FROMEND] {
            let expected = search_index(&src, &needle, direction == FIND_FROMEND);
            assert_eq!(
                call!(FindStringOrdinal(direction, &src, &needle, false)),
                expected
            );
            assert_eq!(
                call!(FindNLSString(US, direction, &src, &needle, None)),
                expected
            );
            assert_eq!(
                call!(FindNLSStringEx(
                    US_NAME,
                    direction,
                    &src,
                    &needle,
                    None,
                    None,
                    None,
                    LPARAM(0)
                )),
                expected
            );
        }
        let first = if src.starts_with(&needle) { 0 } else { -1 };
        let last = if src.ends_with(&needle) {
            (src.len() - needle.len()) as i32
        } else {
            -1
        };
        assert_eq!(
            call!(FindStringOrdinal(FIND_STARTSWITH, &src, &needle, false)),
            first
        );
        assert_eq!(
            call!(FindStringOrdinal(FIND_ENDSWITH, &src, &needle, false)),
            last
        );
    }
}

fn transformations() {
    assert_eq!(
        checked("FoldStringA", 8, false, |out| call!(FoldStringA(
            MAP_PRECOMPOSED,
            b"aBc",
            Some(out)
        ))),
        b"aBc"
    );
    assert_eq!(
        checked("FoldStringW", 8, false, |out| call!(FoldStringW(
            MAP_PRECOMPOSED,
            &wide("aBc"),
            Some(out)
        ))),
        wide("aBc")
    );
    for (mode, expected) in [(LCMAP_LOWERCASE, "abc"), (LCMAP_UPPERCASE, "ABC")] {
        let ansi = checked("LCMapStringA", 3, false, |out| {
            call!(LCMapStringA(
                US,
                mode,
                b"aBc",
                Some(PSTR(out.as_mut_ptr())),
                out.len() as i32
            ))
        });
        let utf16 = checked("LCMapStringW", 3, false, |out| {
            call!(LCMapStringW(
                US,
                mode,
                &wide("aBc"),
                Some(PWSTR(out.as_mut_ptr())),
                out.len() as i32
            ))
        });
        let named = checked("LCMapStringEx", 3, false, |out| {
            call!(LCMapStringEx(
                US_NAME,
                mode,
                &wide("aBc"),
                Some(out),
                None,
                None,
                LPARAM(0)
            ))
        });
        assert_eq!(ansi, expected.as_bytes());
        assert_eq!(utf16, wide(expected));
        assert_eq!(named, utf16);
    }
    for (form, src, result) in [
        (NormalizationC, "A\u{30a}", "Å"),
        (NormalizationD, "Å", "A\u{30a}"),
        (NormalizationKC, "ﬁ", "fi"),
        (NormalizationKD, "ﬁ", "fi"),
    ] {
        for (source, expected) in [(src, result), ("abc123", "abc123")] {
            let out = checked("NormalizeString", 32, false, |out| {
                call!(NormalizeString(form, &wide(source), Some(out)))
            });
            assert_eq!(out, wide(expected));
        }
    }
    for (name, ace) in [("example", "example"), ("bücher", "xn--bcher-kva")] {
        let ascii = checked("IdnToAscii", 64, false, |out| {
            call!(IdnToAscii(0, &wide(name), Some(out)))
        });
        assert_eq!(ascii, wide(ace));
        assert!(ascii.iter().all(|c| *c < 128));
        let unicode = checked("IdnToUnicode", 64, false, |out| {
            call!(IdnToUnicode(0, &ascii, Some(out)))
        });
        assert_eq!(unicode, wide(name));
    }
    let prepared = checked("IdnToNameprepUnicode", 32, false, |out| {
        call!(IdnToNameprepUnicode(0, &wide("example"), Some(out)))
    });
    assert_eq!(prepared, wide("example"));

    for input in ["ASCII", "a\0b", "Å€🦀"] {
        let units = wide(input);
        let count = call!(WideCharToMultiByte(
            CP_UTF8,
            WC_ERR_INVALID_CHARS,
            &units,
            None,
            PCSTR::null(),
            None
        ));
        assert_eq!(count as usize, input.len());
        let bytes = checked("WideCharToMultiByte", input.len(), false, |out| {
            call!(WideCharToMultiByte(
                CP_UTF8,
                WC_ERR_INVALID_CHARS,
                &units,
                Some(out),
                PCSTR::null(),
                None
            ))
        });
        assert_eq!(bytes, input.as_bytes());
        assert!((units.len()..=3 * units.len()).contains(&bytes.len()));
    }
    for invalid in [[0xd800], [0xdc00]] {
        assert_eq!(
            call!(WideCharToMultiByte(
                CP_UTF8,
                WC_ERR_INVALID_CHARS,
                &invalid,
                None,
                PCSTR::null(),
                None
            )),
            0
        );
    }
    for capacity in [1, 3, 5, 6] {
        let mut a = [0xccu8; 7];
        let mut w = [0xccu16; 7];
        assert_eq!(
            call!(lstrcpynA(&mut a[..capacity], s!("abcd"))).0,
            a.as_mut_ptr()
        );
        assert_eq!(
            call!(lstrcpynW(&mut w[..capacity], w!("abcd"))).0,
            w.as_mut_ptr()
        );
        let used = (capacity - 1).min(4);
        assert_eq!(&a[..used], &b"abcd"[..used]);
        assert_eq!(&w[..used], &wide("abcd")[..used]);
        assert_eq!((a[used], w[used]), (0, 0));
        assert_eq!((a[capacity], w[capacity]), (0xcc, 0xcc));
    }
}

// Check the size query, then an exact-size write. These selected textual APIs
// report a count in destination units including the final NUL.
fn text<T: Copy + Eq + std::fmt::Debug + From<u8>>(
    label: &str,
    mut invoke: impl FnMut(Option<&mut [T]>) -> i32,
) -> Vec<T> {
    let count = invoke(None);
    assert!(
        (1..=512).contains(&count),
        "{label} size query returned {count}"
    );
    let out = checked(label, count as usize, true, |b| invoke(Some(b)));
    assert_eq!(out.len() + 1, count as usize, "{label}");
    out
}

fn locale_info() {
    // ISO 3166 US is geographic location 244. The default user's location
    // is never compared to this fixture or included in the output.
    assert_eq!(
        checked("GetGeoInfoA", 16, true, |b| call!(GetGeoInfoA(
            244,
            GEO_ISO2,
            Some(b),
            0
        ))),
        b"US"
    );
    assert_eq!(
        checked("GetGeoInfoW", 16, true, |b| call!(GetGeoInfoW(
            244,
            GEO_ISO2,
            Some(b),
            0
        ))),
        wide("US")
    );
    // MSDN describes a byte count for Ex. The binding supplies a count
    // of u16 elements. Check both the contract's byte bound and actual text.
    let mut country = [0xccu16; 16];
    let count = call!(GetGeoInfoEx(w!("US"), GEO_ISO3, Some(&mut country)));
    assert!((1..=2 * country.len() as i32).contains(&count));
    assert_eq!(&country[..4], wide("USA\0"));
    assert!(matches!(count, 4 | 8));
    let mut name = [0xccu16; 128];
    let length = call!(GetUserDefaultGeoName(&mut name));
    assert!((0..=name.len() as i32).contains(&length));
    if length > 0 {
        assert_eq!(name[length as usize - 1], 0);
    }
    assert_eq!(
        text("GetLocaleInfoA", |b| call!(GetLocaleInfoA(
            US,
            LOCALE_SISO639LANGNAME,
            b
        ))),
        b"en"
    );
    assert_eq!(
        text("GetLocaleInfoEx", |b| call!(GetLocaleInfoEx(
            US_NAME,
            LOCALE_SISO639LANGNAME,
            b
        ))),
        wide("en")
    );
    assert_eq!(
        checked("ResolveLocaleName", 85, true, |b| call!(ResolveLocaleName(
            US_NAME,
            Some(b)
        ))),
        wide("en-US")
    );
    let scripts = checked("GetStringScripts", 64, true, |b| {
        call!(GetStringScripts(0, w!("abc"), 3, Some(b)))
    });
    assert_eq!(scripts, wide("Latn;"));
    assert_eq!(scripts.len() % 5, 0);
    assert!(scripts.as_chunks::<5>().0.iter().all(|s| s[4] == 59));
}

fn calendar() {
    let cal = CAL_GREGORIAN;
    let kind = CAL_SMONTHNAME1;
    let a = text("GetCalendarInfoA", |b| {
        call!(GetCalendarInfoA(US, cal, kind, b, None))
    });
    let w = text("GetCalendarInfoW", |b| {
        call!(GetCalendarInfoW(US, cal, kind, b, None))
    });
    let e = text("GetCalendarInfoEx", |b| {
        call!(GetCalendarInfoEx(
            US_NAME,
            cal,
            PCWSTR::null(),
            kind,
            b,
            None
        ))
    });
    assert!(!a.is_empty() && !w.is_empty());
    assert_eq!(w, e);

    let kind = CAL_ICALINTVALUE | CAL_RETURN_NUMBER;
    let mut numbers = [0; 3];
    assert_eq!(
        call!(GetCalendarInfoA(US, cal, kind, None, Some(&mut numbers[0]))),
        4
    );
    assert_eq!(
        call!(GetCalendarInfoW(US, cal, kind, None, Some(&mut numbers[1]))),
        2
    );
    assert_eq!(
        call!(GetCalendarInfoEx(
            US_NAME,
            cal,
            PCWSTR::null(),
            kind,
            None,
            Some(&mut numbers[2])
        )),
        2
    );
    assert_eq!(numbers, [cal; 3]);
}

fn formats() {
    let time = SYSTEMTIME {
        wYear: 2024,
        wMonth: 2,
        wDay: 29,
        wHour: 13,
        wMinute: 45,
        wSecond: 12,
        ..Default::default()
    };
    let date_format = w!("yyyyMMdd");
    let time_format = w!("HHmmss");
    assert_eq!(
        text("GetDateFormatA", |b| call!(GetDateFormatA(
            US,
            0,
            Some(&time),
            s!("yyyyMMdd"),
            b
        ))),
        b"20240229"
    );
    assert_eq!(
        text("GetDateFormatW", |b| call!(GetDateFormatW(
            US,
            0,
            Some(&time),
            date_format,
            b
        ))),
        wide("20240229")
    );
    assert_eq!(
        text("GetDateFormatEx", |b| call!(GetDateFormatEx(
            US_NAME,
            ENUM_DATE_FORMATS_FLAGS(0),
            Some(&time),
            date_format,
            b,
            PCWSTR::null()
        ))),
        wide("20240229")
    );
    assert_eq!(
        text("GetTimeFormatA", |b| call!(GetTimeFormatA(
            US,
            0,
            Some(&time),
            s!("HHmmss"),
            b
        ))),
        b"134512"
    );
    assert_eq!(
        text("GetTimeFormatW", |b| call!(GetTimeFormatW(
            US,
            0,
            Some(&time),
            time_format,
            b
        ))),
        wide("134512")
    );
    assert_eq!(
        text("GetTimeFormatEx", |b| call!(GetTimeFormatEx(
            US_NAME,
            TIME_FORMAT_FLAGS(0),
            Some(&time),
            time_format,
            b
        ))),
        wide("134512")
    );
    let ticks = 3723 * 10_000_000u64;
    let format = w!("hh:mm:ss");
    assert_eq!(
        text("GetDurationFormat", |b| call!(GetDurationFormat(
            US, 0, None, ticks, format, b
        ))),
        wide("01:02:03")
    );
    assert_eq!(
        text("GetDurationFormatEx", |b| call!(GetDurationFormatEx(
            US_NAME, 0, None, ticks, format, b
        ))),
        wide("01:02:03")
    );

    let flags = LOCALE_NOUSEROVERRIDE;
    let value = w!("1234.50");
    let a = text("GetNumberFormatA", |b| {
        call!(GetNumberFormatA(US, flags, s!("1234.50"), None, b))
    });
    let w = text("GetNumberFormatW", |b| {
        call!(GetNumberFormatW(US, flags, value, None, b))
    });
    let ex = text("GetNumberFormatEx", |b| {
        call!(GetNumberFormatEx(US_NAME, flags, value, None, b))
    });
    assert_eq!(a, b"1,234.50");
    assert_eq!(w, wide("1,234.50"));
    assert_eq!(ex, w);
    let a = text("GetCurrencyFormatA", |b| {
        call!(GetCurrencyFormatA(US, flags, s!("1234.50"), None, b))
    });
    let w = text("GetCurrencyFormatW", |b| {
        call!(GetCurrencyFormatW(US, flags, value, None, b))
    });
    let ex = text("GetCurrencyFormatEx", |b| {
        call!(GetCurrencyFormatEx(US_NAME, flags, value, None, b))
    });
    assert_eq!(a, b"$1,234.50");
    assert_eq!(w, wide("$1,234.50"));
    assert_eq!(ex, w);
}

pub fn exercise() {
    comparisons();
    transformations();
    locale_info();
    calendar();
    formats();
}
