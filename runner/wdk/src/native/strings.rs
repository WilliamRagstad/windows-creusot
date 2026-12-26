use super::*;
use crate::model::digits;
use windows::Win32::System::{Kernel::STRING, WindowsProgramming::RtlFreeUnicodeString};
use windows::core::{GUID, PCWSTR, PSTR, PWSTR};

fn wide(buf: &mut [u16], used: usize) -> UNICODE_STRING {
    assert!(used <= buf.len());
    UNICODE_STRING {
        Length: u16::try_from(2 * used).unwrap(),
        MaximumLength: u16::try_from(size_of_val(buf)).unwrap(),
        Buffer: PWSTR(buf.as_mut_ptr()),
    }
}

fn narrow(buf: &mut [u8]) -> STRING {
    assert_eq!(buf.last(), Some(&0));
    let n = u16::try_from(buf.len()).unwrap();
    STRING {
        Length: n - 1,
        MaximumLength: n,
        Buffer: PSTR(buf.as_mut_ptr()),
    }
}

fn check_output(buf: &[u16], descriptor: &UNICODE_STRING, expected: &str) {
    assert_eq!(descriptor.Buffer.0.cast_const(), buf.as_ptr());
    let units: Vec<_> = expected.encode_utf16().collect();
    assert_eq!(descriptor.Length as usize, 2 * units.len());
    assert_eq!(&buf[..units.len()], units);
}

pub(super) fn exercise(c: &mut Calls) {
    for ch in 0..=127u8 {
        assert_eq!(
            call!(c, sys::RtlUpperChar(ch as i8)),
            ch.to_ascii_uppercase() as i8
        );
        assert_eq!(
            call!(c, sys::RtlUpcaseUnicodeChar(ch.into())),
            ch.to_ascii_uppercase() as u16
        );
        assert_eq!(
            call!(c, sys::RtlDowncaseUnicodeChar(ch.into())),
            ch.to_ascii_lowercase() as u16
        );
    }
    for a in ["", "A", "a", "AB", "aB", "A\0B", "zZ", "0!"] {
        let mut bytes: Vec<_> = a.bytes().chain([0]).collect();
        let an = narrow(&mut bytes);
        let mut units: Vec<_> = a.encode_utf16().chain([0]).collect();
        let aw = wide(&mut units, a.len());
        let need = 2 * (a.len() + 1) as u32;
        assert_eq!(call!(c, sys::RtlxAnsiStringToUnicodeSize(&an)), need);
        assert_eq!(call!(c, fs::RtlxOemStringToUnicodeSize(&an)), need);
        for fold in [0, 1] {
            let key = |s: &str| {
                if fold != 0 {
                    s.to_ascii_uppercase()
                } else {
                    s.to_owned()
                }
            };
            let first = key(a);
            let hash = first
                .bytes()
                .fold(0u32, |v, ch| v.wrapping_mul(65599).wrapping_add(ch.into()));
            for algorithm in [0, 1, u32::MAX] {
                let mut value = 0;
                let status = call!(
                    c,
                    sys::RtlHashUnicodeString(&aw, fold, algorithm, &mut value)
                );
                if algorithm > 1 {
                    assert_eq!(status, STATUS_INVALID_PARAMETER);
                } else {
                    assert_eq!(status, STATUS_SUCCESS);
                    assert_eq!(value, hash);
                }
            }
            for b in [a, "", "A", "ab", "A\0B", "A\0C", "Zero"] {
                let mut bytes_b: Vec<_> = b.bytes().chain([0]).collect();
                let mut units_b: Vec<_> = b.encode_utf16().chain([0]).collect();
                let bn = narrow(&mut bytes_b);
                let bw = wide(&mut units_b, b.len());
                // Explicit pointer-identity witnesses cover the alias guards.
                let (bn, bw) = if a == b { (&an, &aw) } else { (&bn, &bw) };
                let second = key(b);
                let order = first.cmp(&second);
                assert_eq!(
                    call!(c, sys::RtlCompareString(&an, bn, fold)).cmp(&0),
                    order
                );
                assert_eq!(
                    call!(c, sys::RtlCompareUnicodeString(&aw, bw, fold)).cmp(&0),
                    order
                );
                assert_eq!(
                    call!(
                        c,
                        sys::RtlCompareUnicodeStrings(&units[..a.len()], &units_b[..b.len()], fold)
                    )
                    .cmp(&0),
                    order
                );
                assert_eq!(
                    call!(c, sys::RtlEqualString(&an, bn, fold)) != 0,
                    first == second
                );
                assert_eq!(
                    call!(c, sys::RtlEqualUnicodeString(&aw, bw, fold)) != 0,
                    first == second
                );
                assert_eq!(
                    call!(c, fs::RtlPrefixString(&an, bn, fold)) != 0,
                    second.starts_with(&first)
                );
                assert_eq!(
                    call!(c, sys::RtlPrefixUnicodeString(&aw, bw, fold)) != 0,
                    second.starts_with(&first)
                );
            }
        }
        let mut out = [0u16; 16];
        let mut desc = wide(&mut out, 0);
        assert_eq!(
            call!(c, sys::RtlAppendUnicodeStringToString(&mut desc, &aw)),
            STATUS_SUCCESS
        );
        check_output(&out, &desc, a);
        let suffix = PCWSTR(units.as_ptr());
        assert_eq!(
            call!(c, sys::RtlAppendUnicodeToString(&mut desc, suffix)),
            STATUS_SUCCESS
        );
        check_output(
            &out,
            &desc,
            &format!("{a}{}", a.split('\0').next().unwrap()),
        );
        if !a.is_empty() {
            let mut short = wide(&mut out[..1], 1);
            assert_eq!(
                call!(c, sys::RtlAppendUnicodeStringToString(&mut short, &aw)),
                STATUS_BUFFER_TOO_SMALL
            );
            assert_eq!(
                call!(c, sys::RtlAppendUnicodeToString(&mut short, suffix)),
                STATUS_BUFFER_TOO_SMALL
            );
        }
    }
    integers(c);
    guids(c);
}

fn integers(c: &mut Calls) {
    let mut buffer = [0u16; 68];
    for base in [None, Some(0), Some(2), Some(8), Some(10), Some(16)] {
        for value in [0, 1, 42, 0x7fffffff, u32::MAX as u64, 1 << 63, u64::MAX] {
            let mut out = wide(&mut buffer, 0);
            let expected = digits(value, base);
            assert_eq!(
                call!(c, sys::RtlInt64ToUnicodeString(value, base, &mut out)),
                STATUS_SUCCESS
            );
            check_output(&buffer, &out, &expected);
            if let Ok(value) = u32::try_from(value) {
                let mut out = wide(&mut buffer, 0);
                assert_eq!(
                    call!(c, sys::RtlIntegerToUnicodeString(value, base, &mut out)),
                    STATUS_SUCCESS
                );
                check_output(&buffer, &out, &expected);
                let mut parsed = 0;
                assert_eq!(
                    call!(c, sys::RtlUnicodeStringToInteger(&out, base, &mut parsed)),
                    STATUS_SUCCESS
                );
                assert_eq!(parsed, value);
            }
        }
    }
    let mut out = wide(&mut buffer[..1], 0);
    assert_eq!(
        call!(c, sys::RtlIntegerToUnicodeString(123, None, &mut out)),
        STATUS_BUFFER_OVERFLOW
    );
    assert_eq!(
        call!(c, sys::RtlInt64ToUnicodeString(123, None, &mut out)),
        STATUS_BUFFER_OVERFLOW
    );
    let mut out = wide(&mut buffer, 0);
    assert_eq!(
        call!(c, sys::RtlIntegerToUnicodeString(123, Some(3), &mut out)),
        STATUS_INVALID_PARAMETER
    );
    assert_eq!(
        call!(c, sys::RtlInt64ToUnicodeString(123, Some(3), &mut out)),
        STATUS_INVALID_PARAMETER
    );
}

struct SavedText(UNICODE_STRING);
impl Drop for SavedText {
    fn drop(&mut self) {
        unsafe { RtlFreeUnicodeString(&mut self.0) }
    }
}

fn guids(c: &mut Calls) {
    for value in [0, 0xdefedcba0123456789abcdef01234567, u128::MAX] {
        let original = GUID::from_u128(value);
        let mut text = UNICODE_STRING::default();
        assert_eq!(
            call!(c, sys::RtlStringFromGUID(&original, &mut text)),
            STATUS_SUCCESS
        );
        let text = SavedText(text);
        assert!(!text.0.Buffer.is_null());
        assert_eq!(text.0.Length, 76);
        let mut parsed = GUID::default();
        assert_eq!(
            call!(c, sys::RtlGUIDFromString(&text.0, &mut parsed)),
            STATUS_SUCCESS
        );
        assert_eq!(parsed, original);
    }
    let mut invalid = [b'?' as u16, 0];
    let desc = wide(&mut invalid, 1);
    assert!(call!(c, sys::RtlGUIDFromString(&desc, &mut GUID::default())).0 < 0);
}
