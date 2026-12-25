//! Counted text for strict CP_UTF8. A single scalar cannot cross a slice boundary.
//! The bit patterns follow RFC 3629 §4 and Unicode D91/D92.
use creusot_std::prelude::*;
use windows::Win32::Globalization::{
    HIGH_SURROGATE_END, HIGH_SURROGATE_START, LOW_SURROGATE_END, LOW_SURROGATE_START,
};

/// An RFC 3629 byte sequence for a scalar whose range is checked by `wide_scalar`.
/// The lead byte fixes the width. Every continuation carries six bits.
#[logic(open)]
pub fn byte_encoding(bytes: Seq<u8>, scalar: Int) -> bool {
    pearlite! {
        if scalar < 0x80 {
            bytes.len() == 1 && bytes[0]@ == scalar
        } else if scalar < 0x800 {
            bytes.len() == 2 && bytes[0]@ == 0xc0 + scalar / 64
                && bytes[1]@ == 0x80 + scalar % 64
        } else if scalar <= u16::MAX@ {
            bytes.len() == 3 && bytes[0]@ == 0xe0 + scalar / 64 / 64
                && bytes[1]@ == 0x80 + scalar / 64 % 64
                && bytes[2]@ == 0x80 + scalar % 64
        } else {
            bytes.len() == 4 && bytes[0]@ == 0xf0 + scalar / 64 / 64 / 64
                && bytes[1]@ == 0x80 + scalar / 64 / 64 % 64
                && bytes[2]@ == 0x80 + scalar / 64 % 64
                && bytes[3]@ == 0x80 + scalar % 64
        }
    }
}

/// A non-surrogate BMP unit or one high/low pair with ten payload bits each.
#[logic(open)]
pub fn wide_scalar(units: Seq<u16>, scalar: Int) -> bool {
    pearlite! {
        (units.len() == 1 && scalar == units[0]@
            && (scalar < HIGH_SURROGATE_START@ || LOW_SURROGATE_END@ < scalar))
        || (units.len() == 2
            && HIGH_SURROGATE_START@ <= units[0]@ && units[0]@ <= HIGH_SURROGATE_END@
            && LOW_SURROGATE_START@ <= units[1]@ && units[1]@ <= LOW_SURROGATE_END@
            && scalar == u16::MAX@ + 1 + (units[0]@ - HIGH_SURROGATE_START@) * 1024
                + units[1]@ - LOW_SURROGATE_START@)
    }
}

/// Parallel boundary sequences partition both inputs into corresponding scalars.
/// Strictly increasing offsets and shared endpoints exclude omissions and duplicates.
/// Zero bytes are ordinary data and neither side gains a terminator.
#[logic(open)]
pub fn transcodes(bytes: Seq<u8>, units: Seq<u16>) -> bool {
    pearlite! {
        exists<b: Seq<Int>, w: Seq<Int>>
            b.len() > 0 && b.len() == w.len() && b[0] == 0 && w[0] == 0
            && b[b.len() - 1] == bytes.len() && w[w.len() - 1] == units.len()
            && (forall<i: Int> 0 <= i && i + 1 < b.len() ==>
                0 <= b[i] && b[i] < b[i + 1] && b[i + 1] <= bytes.len()
                && 0 <= w[i] && w[i] < w[i + 1] && w[i + 1] <= units.len()
                && (exists<c: Int> wide_scalar(units.subsequence(w[i], w[i + 1]), c)
                    && byte_encoding(bytes.subsequence(b[i], b[i + 1]), c)))
    }
}

/// None is the canonical query. An empty slice can share the input address,
/// which Windows rejects even though Rust allows disjoint zero-sized borrows.
#[logic(open)]
pub fn strict_count(src: &[u8], dst: Option<&mut [u16]>, count: Int) -> bool {
    pearlite! {
        let cap = match dst { None => 0, Some(b) => (*b)@.len() };
        if count == 0 {
            (match dst { None => false, Some(b) => (*b)@.len() == 0 })
                || !(exists<u: Seq<u16>> transcodes(src@, u) && (cap == 0 || u.len() <= cap))
        } else {
            (cap == 0 || count <= cap)
                && (exists<u: Seq<u16>> u.len() == count && transcodes(src@, u))
        }
    }
}

/// Observe exactly the returned prefix on a successful non-query write.
#[logic(open, prophetic)]
pub fn strict_write(src: &[u8], dst: Option<&mut [u16]>, count: Int) -> bool {
    pearlite! {
        match dst {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && 0 < count && count <= (*b)@.len()
                && transcodes(src@, (^b)@.subsequence(0, count)),
        }
    }
}
