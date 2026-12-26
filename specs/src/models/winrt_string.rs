//! Immutable HSTRING values in the pinned windows-strings projection.
//! The logical sequence excludes the trailing terminator and preserves
//! embedded zeroes and unpaired surrogates. No pointer identity is assumed.
use creusot_std::prelude::*;
use windows::core::HSTRING;

/// An uninterpreted observation, linked to the public UTF-16 slice by Deref.
/// This by itself adds no axiom about arbitrary strings.
#[logic(opaque)]
pub fn units(_value: HSTRING) -> Seq<u16> {
    dead
}

/// Every input scalar consumes exactly one or two consecutive code units.
/// The witness lists offsets before each scalar and the final string length.
#[logic(open)]
pub fn utf16(text: Seq<char>, wide: Seq<u16>) -> bool {
    pearlite! {
        exists<offset: Seq<Int>> offset.len() == text.len() + 1 &&
            offset[0] == 0 && offset[text.len()] == wide.len() &&
            (forall<i: Int> 0 <= i && i < text.len() ==>
                0 <= offset[i] && offset[i + 1] <= wide.len() &&
                if text[i]@ < 0x10000 {
                    offset[i + 1] == offset[i] + 1 && wide[offset[i]]@ == text[i]@
                } else {
                    offset[i + 1] == offset[i] + 2 &&
                    wide[offset[i]]@ == 0xd800 + (text[i]@ - 0x10000) / 1024 &&
                    wide[offset[i] + 1]@ == 0xdc00 + (text[i]@ - 0x10000) % 1024
                })
    }
}

/// windows-strings allocates two bytes per input unit, plus a C-layout
/// header (including one terminator), and stores the count in a u32.
/// For UTF-8 input the allocation bound is the byte count before decoding.
#[logic(open)]
pub fn fits(count: Int) -> bool {
    pearlite! {
        0 <= count && count <= u32::MAX@ &&
        2 * count + (if usize::MAX@ == u32::MAX@ { 28 } else { 32 }) <= usize::MAX@
    }
}

extern_spec! {
    impl HSTRING {
        #[ensures(units(result).len() == 0)]
        fn new() -> Self;

        #[requires(fits(value@.len()))]
        #[ensures(units(result) == value@)]
        fn from_wide(value: &[u16]) -> Self;
    }

    impl core::ops::Deref for HSTRING {
        #[ensures(result@ == units(*self))]
        #[ensures(result@.len() <= u32::MAX@)]
        fn deref(&self) -> &[u16];
    }

    impl core::default::Default for HSTRING {
        #[ensures(units(result).len() == 0)]
        fn default() -> Self;
    }

    impl core::clone::Clone for HSTRING {
        #[ensures(units(result) == units(*self))]
        fn clone(&self) -> Self;
    }

    impl core::convert::From<&str> for HSTRING {
        #[requires(fits(value@.to_bytes().len()))]
        #[ensures(utf16(value@, units(result)))]
        fn from(value: &str) -> Self;
    }

    impl core::convert::From<String> for HSTRING {
        #[requires(fits(value@.to_bytes().len()))]
        #[ensures(utf16(value@, units(result)))]
        fn from(value: String) -> Self;
    }

    impl core::convert::From<&String> for HSTRING {
        #[requires(fits(value@.to_bytes().len()))]
        #[ensures(utf16(value@, units(result)))]
        fn from(value: &String) -> Self;
    }
}
