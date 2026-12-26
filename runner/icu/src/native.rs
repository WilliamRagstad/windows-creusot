//! Only fixtures and ownership live here. Every checked call goes through
//! Suite's generated wrappers, including when a pointer value is discarded.
use super::{Suite, icu::*};
#[cfg(any(icu_map, icu_trie, icu_mutable))]
use std::ptr::null;
use std::ptr::null_mut;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{PCSTR, PCWSTR};

/// Lifetime of the ICU service objects stays strictly inside the apartment.
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

struct Owned<T>(*mut T, unsafe fn(*mut T));
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        unsafe { (self.1)(self.0) }
    }
}

fn owned<T>(p: *mut T, close: unsafe fn(*mut T), status: UErrorCode) -> Owned<T> {
    assert!(!p.is_null(), "ICU fixture creation failed: {status:?}");
    let handle = Owned(p, close);
    ready(status);
    handle
}

fn ready(code: UErrorCode) {
    // Successful fixture setup permits ICU warnings (negative codes).
    assert!(code.0 <= 0, "ICU fixture unavailable: {code:?}");
}

pub(super) fn exercise(s: &mut Suite) {
    // Legacy ICU imports on Windows require a COM apartment.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
        .ok()
        .unwrap();
    let _apartment = Apartment;
    properties(s);
    strings(s);
    conversions(s);
    objects(s);
}

fn properties(s: &mut Suite) {
    // Scalar arguments. All object type and code point bounds are checked in
    // the wrappers before calling the corresponding windows-rs function.
    unsafe {
        for c in 0..=0x10ffff {
            s.u_charDirection(c);
            s.ublock_getCode(c);
            // Includes surrogates, private use and noncharacters on every plane.
            for prop in [1, 24, 31] {
                s.u_getIntPropertyValue(c, UProperty(prop));
                s.u_hasBinaryProperty(c, UProperty(prop));
            }
        }
        for prop in (0..=43).chain([4096, 4098, 4101, 4105, 4117]) {
            s.u_getIntPropertyMinValue(UProperty(prop));
            s.u_getIntPropertyMaxValue(UProperty(prop));
            for c in (0..128).chain([0x3c2, 0xd801, 0xffff, 0x1f642]) {
                s.u_getIntPropertyValue(c, UProperty(prop));
                s.u_hasBinaryProperty(c, UProperty(prop));
            }
        }
        for code in 0..=15 {
            let _ = s.u_errorName(UErrorCode(code));
        }
        for prop in [0, 1, 22, 24, 30, 31, 4101] {
            for choice in [0, 1] {
                let _ = s.u_getPropertyName(UProperty(prop), UPropertyNameChoice(choice));
            }
        }
        for script in [2, 8, 10, 14, 17, 18, 19, 20, 22, 25].map(UScriptCode) {
            let _ = s.uscript_getName(script);
            let _ = s.uscript_getShortName(script);
            s.uscript_getUsage(script);
            s.uscript_isCased(script);
            s.uscript_breaksBetweenLetters(script);
            s.uscript_isRightToLeft(script);
            for c in (0..128).chain([0x600, 0x5D1, 0x30ab, 0x10ffff]) {
                s.uscript_hasScript(c, script);
            }
        }
        for word in 0..=0xffffi32 {
            for order in [word, (word << 16) | 0xfda5, (0xa5a50000u32 as i32) | word] {
                s.ucol_primaryOrder(order);
                s.ucol_secondaryOrder(order);
                s.ucol_tertiaryOrder(order);
            }
        }
    }
}

fn strings(s: &mut Suite) {
    // 1,365 owned UTF-16 vectors. Always terminate *after* the explicit
    // length, even when the vector contains embedded NUL or lone surrogates.
    for n in 0..=5usize {
        for mut word in 0..(1usize << (2 * n)) {
            let mut input = [0u16; 6];
            for v in &mut input[..n] {
                *v = [0, 65, 0xd801, 0xdc11][word & 3];
                word >>= 2;
            }
            let p = input.as_ptr();
            let q = [65u16, 0, 0, 0, 0, 0];
            let k = n as i32;
            // Each comparison and search reads at most n units or a NUL
            // terminator. All pointer equality cases refer to one allocation.
            unsafe {
                s.u_strlen(p);
                for len in [-1, k] {
                    s.u_countChar32(p, len);
                    for threshold in -1..=k + 1 {
                        s.u_strHasMoreChar32Than(p, len, threshold);
                    }
                    for other in [0, 1] {
                        s.u_strFindFirst(p, len, q.as_ptr(), other);
                        s.u_strFindLast(p, len, q.as_ptr(), other);
                    }
                    s.u_strFindFirst(p, len, p, len);
                    s.u_strFindLast(p, len, p, len);
                    for order in [0, 1] {
                        s.u_strCompare(p, len, p, len, order);
                        s.u_strCompare(p, 0, q.as_ptr(), 1, order);
                        s.u_strCompare(q.as_ptr(), 1, p, 0, order);
                    }
                    s.u_strCaseCompare(p, len, p, len, 0, &mut UErrorCode(0));
                }
                for c in [0, 65, 0xd801, 0xdc11] {
                    s.u_memchr(p, c, k);
                    s.u_memrchr(p, c, k);
                    s.u_strchr(p, c);
                    s.u_strrchr(p, c);
                }
                for c in [0, 65, 0x10411] {
                    s.u_memchr32(p, c, k);
                    s.u_memrchr32(p, c, k);
                    s.u_strchr32(p, c);
                    s.u_strrchr32(p, c);
                }
                s.u_memcmp(p, p, k);
                s.u_memcmpCodePointOrder(p, p, k);
                s.u_memcasecmp(p, p, k, 0);
                s.u_strcmp(p, p);
                s.u_strcmpCodePointOrder(p, p);
                s.u_strcasecmp(p, p, 0);
                s.u_strncmp(p, p, k);
                s.u_strncmpCodePointOrder(p, p, k);
                s.u_strncasecmp(p, p, k, 1);
                s.u_strstr(p, p);
                s.u_strrstr(p, p);
                s.u_strspn(p, p);
                s.u_strcspn(p, p);
                s.u_strpbrk(p, p);
                // Capacity covers two strings with a spare terminator and a
                // guard word. Only memmove receives an overlapping span.
                let mut out = [0u16; 16];
                out[15] = 0xface;
                let dst = out.as_mut_ptr();
                s.u_strcpy(dst, p);
                s.u_strcat(dst, p);
                dst.write_bytes(0, 15);
                s.u_strncpy(dst, p, k);
                s.u_strncat(dst, p, k);
                s.u_memcpy(dst, p, k);
                s.u_memmove(dst.add(1), dst, k);
                s.u_memset(dst, 65, k);
                assert_eq!(out[15], 0xface, "write outside fixture capacity");
            }
        }
    }
}

unsafe extern "C" fn at(i: i32, context: *mut core::ffi::c_void) -> u16 {
    // Only installed for the synchronous u_unescapeAt call below.
    let input = unsafe { &*context.cast::<[u16; 5]>() };
    input.get(i as usize).copied().unwrap_or(0)
}

fn conversions(s: &mut Suite) {
    const CAP: i32 = 64;
    let mut wide = [0u16; CAP as usize + 1];
    let mut scalars = [0i32; CAP as usize + 1];
    wide[CAP as usize] = 0xcafe;
    scalars[CAP as usize] = 0xbeef;
    let dst = wide.as_mut_ptr();
    let dst32 = scalars.as_mut_ptr();
    let locale = PCSTR(c"en_US".as_ptr().cast());
    let mut len = 0;
    let mut subs = 0;
    // Distinct live inputs, outputs, counts, substitution and status cells.
    // These small inputs fit even after expansion. A fresh status is used on
    // every call so one failed operation cannot short-circuit the next.
    unsafe {
        for c in (0..128).chain([0x3d2, 0x212a, 0x1f600]) {
            s.u_getFC_NFKC_Closure(c, dst, CAP, &mut UErrorCode(0));
            s.u_getFC_NFKC_Closure(c, null_mut(), 0, &mut UErrorCode(0));
        }
        for text in ["", "Aa", "ÅßΣ", "å\0b", "🙂"] {
            let utf16: Vec<_> = text.encode_utf16().chain([0]).collect();
            let utf32: Vec<_> = text.chars().map(|c| c as i32).chain([0]).collect();
            let bytes: Vec<_> = text.bytes().chain([0]).collect();
            let src = utf16.as_ptr();
            for n in [-1, utf16.len() as i32 - 1] {
                s.u_strToLower(dst, CAP, src, n, locale, &mut UErrorCode(0));
                s.u_strToUpper(dst, CAP, src, n, locale, &mut UErrorCode(0));
                s.u_strToTitle(dst, CAP, src, n, null_mut(), locale, &mut UErrorCode(0));
                s.u_strFoldCase(dst, CAP, src, n, 0, &mut UErrorCode(0));
                s.u_strToUTF32(dst32, CAP, &mut len, src, n, &mut UErrorCode(0));
                s.u_strToUTF32WithSub(
                    dst32,
                    CAP,
                    &mut len,
                    src,
                    n,
                    0xfffd,
                    &mut subs,
                    &mut UErrorCode(0),
                );
                s.u_strFromWCS(dst, CAP, &mut len, PCWSTR(src), n, &mut UErrorCode(0));
            }
            for n in [-1, utf32.len() as i32 - 1] {
                s.u_strFromUTF32(dst, CAP, &mut len, utf32.as_ptr(), n, &mut UErrorCode(0));
                s.u_strFromUTF32WithSub(
                    dst,
                    CAP,
                    &mut len,
                    utf32.as_ptr(),
                    n,
                    0xfffd,
                    &mut subs,
                    &mut UErrorCode(0),
                );
            }
            let src8 = PCSTR(bytes.as_ptr());
            s.u_strFromUTF8Lenient(
                dst,
                CAP,
                &mut len,
                src8,
                text.len() as i32,
                &mut UErrorCode(0),
            );
            for n in [-1, text.len() as i32] {
                s.u_strFromUTF8(dst, CAP, &mut len, src8, n, &mut UErrorCode(0));
                s.u_strFromUTF8(null_mut(), 0, &mut len, src8, n, &mut UErrorCode(0));
                s.u_strFromUTF8WithSub(
                    dst,
                    CAP,
                    &mut len,
                    src8,
                    n,
                    0xfffd,
                    &mut subs,
                    &mut UErrorCode(0),
                );
                s.u_strFromJavaModifiedUTF8WithSub(
                    dst,
                    CAP,
                    &mut len,
                    src8,
                    n,
                    0xfffd,
                    &mut subs,
                    &mut UErrorCode(0),
                );
            }
        }
        let malformed = [0xf0u8, 0x80, 0xff, 0];
        for n in [0, 1, 2, 3] {
            s.u_strFromUTF8WithSub(
                dst,
                CAP,
                &mut len,
                PCSTR(malformed.as_ptr()),
                n,
                0xfffd,
                &mut subs,
                &mut UErrorCode(0),
            );
        }
        s.u_unescape(PCSTR(c"\\u0041\\n".as_ptr().cast()), dst, CAP);
        let mut escape = [117u16, 48, 48, 52, 49];
        s.u_unescapeAt(Some(at), &mut 0, 5, (&raw mut escape).cast());
    }
    assert_eq!(wide[CAP as usize], 0xcafe);
    assert_eq!(scalars[CAP as usize], 0xbeef);
}

fn objects(s: &mut Suite) {
    // All mutable objects are constructed by the OS ICU, used synchronously
    // and closed in this function. The property map is a borrowed singleton.
    let text = [65u16, 66, 67, 0];
    let bytes = PCSTR(c"ABC".as_ptr().cast());
    let mut status = UErrorCode(0);
    unsafe {
        let bi = owned(
            ubrk_open(
                UBRK_CHARACTER,
                PCSTR(c"en_US".as_ptr().cast()),
                text.as_ptr(),
                3,
                &mut status,
            ),
            ubrk_close,
            status,
        );
        s.ubrk_first(bi.0);
        s.ubrk_current(bi.0);
        for _ in 0..4 {
            s.ubrk_next(bi.0);
        }
        s.ubrk_last(bi.0);
        for _ in 0..4 {
            s.ubrk_previous(bi.0);
        }
        for offset in 0..=3 {
            s.ubrk_isBoundary(bi.0, offset);
            s.ubrk_following(bi.0, offset);
            s.ubrk_preceding(bi.0, offset);
        }

        for (start, end) in [(0, 127), (65, 66), (0x10000, 0x10ffff)] {
            let set = owned(uset_open(start, end), uset_close, UErrorCode(0));
            s.uset_containsAll(set.0, set.0);
            s.uset_equals(set.0, set.0);
            s.uset_size(set.0);
            s.uset_getItemCount(set.0);
            let mut ser = USerializedSet::default();
            uset_setSerializedToOne(&mut ser, start);
            s.uset_getSerializedRangeCount(&ser);
            for c in [0, 1, 65, 66, 127, 0x10000, 0x10ffff] {
                s.uset_charAt(set.0, c);
                s.uset_indexOf(set.0, c);
            }
            for n in 0..=3 {
                s.uset_containsAllCodePoints(set.0, text.as_ptr(), n);
                for mode in [0, 1, 2].map(USetSpanCondition) {
                    s.uset_span(set.0, text.as_ptr(), n, mode);
                    s.uset_spanBack(set.0, text.as_ptr(), n, mode);
                    s.uset_spanUTF8(set.0, bytes, n, mode);
                    s.uset_spanBackUTF8(set.0, bytes, n, mode);
                }
            }
        }

        #[cfg(any(icu_map, icu_trie, icu_mutable))]
        let mut status = UErrorCode(0);
        #[cfg(icu_map)]
        let map = u_getIntPropertyMap(UCHAR_GENERAL_CATEGORY, &mut status);
        #[cfg(icu_map)]
        ready(status);
        #[cfg(icu_map)]
        assert!(!map.is_null());
        #[cfg(any(icu_trie, icu_mutable))]
        let mutable = owned(
            umutablecptrie_open(0, 255, &mut status),
            umutablecptrie_close,
            status,
        );
        #[cfg(icu_trie)]
        let trie = owned(
            umutablecptrie_buildImmutable(
                mutable.0,
                UCPTRIE_TYPE_FAST,
                UCPTRIE_VALUE_BITS_16,
                &mut status,
            ),
            ucptrie_close,
            status,
        );
        #[cfg(any(icu_map, icu_trie, icu_mutable))]
        for start in [
            -1, 0, 65, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0x10ffff, 0x110000,
        ] {
            for mode in [0, 1, 2].map(UCPMapRangeOption) {
                #[cfg(icu_map)]
                s.ucpmap_getRange(map, start, mode, 1, null_mut(), null(), &mut 0);
                #[cfg(icu_trie)]
                s.ucptrie_getRange(trie.0, start, mode, 1, null_mut(), null(), &mut 0);
                #[cfg(icu_mutable)]
                s.umutablecptrie_getRange(mutable.0, start, mode, 1, null_mut(), null(), &mut 0);
            }
        }
    }
}
