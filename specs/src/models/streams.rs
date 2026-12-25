//! Concrete in-memory WinRT streams. The client supplies stable instance
//! identities and exclusive access for transitions. See docs/streams.md.
use creusot_std::{
    ghost::Perm,
    prelude::*,
    std::ptr::{PointerExt, SlicePointerExt},
};
use windows::{
    Storage::Streams::{Buffer, DataReader},
    core::Result as WinResult,
};

/// An observed reference with a client-assigned, never recycled identity.
/// All aliases of one live object have the same instance number.
pub struct Alias<T> {
    pub reference: T,
    pub instance: Int,
}

/// Current revision of the backing object. None means no byte can be
/// justified at this position. It makes no claim about the physical bits.
pub struct Image {
    pub instance: Int,
    pub revision: Int,
    pub length: Int,
    pub bytes: Seq<Option<u8>>,
}

#[logic(open)]
pub fn valid(b: Image) -> bool {
    pearlite! {
        b.instance >= 0 && b.revision >= 0
        && 0 <= b.length && b.length <= b.bytes.len() && b.bytes.len() <= u32::MAX@
    }
}

/// Successful Capacity and Length observations on the same revision.
#[logic(open)]
pub fn observed(a: Alias<Buffer>, b: Image, capacity: u32, length: u32) -> bool {
    pearlite! {
        valid(b) && a.instance == b.instance
        && b.bytes.len() == capacity@ && b.length == length@
    }
}

/// A successful Create followed by an observed empty Length. Do not
/// assume any particular contents of the underlying allocation.
#[logic(open)]
pub fn empty(a: Alias<Buffer>, b: Image, capacity: u32) -> bool {
    pearlite! {
        observed(a, b, capacity, 0u32) && b.revision == 0
        && (forall<i: Int> 0 <= i && i < b.bytes.len() ==> b.bytes[i] == None)
    }
}

/// Exclusive SetLength. Keep knowledge only about the retained prefix.
/// An error discards the snapshot, rather than assuming rollback.
#[logic(open)]
pub fn set_length(
    a: Alias<Buffer>,
    before: Image,
    requested: u32,
    outcome: WinResult<()>,
    next: Option<Image>,
) -> bool {
    pearlite! {
        a.instance == before.instance && valid(before)
        && match (outcome, next) {
            (Ok(()), Some(after)) =>
                valid(after) && after.instance == before.instance
                && after.revision == before.revision + 1
                && after.bytes.len() == before.bytes.len() && after.length == requested@
                && (forall<i: Int> 0 <= i && i < after.bytes.len() ==>
                    after.bytes[i] == (if i < before.length && i < after.length {
                        before.bytes[i]
                    } else { None })),
            (Err(_), None) => true,
            _ => false,
        }
    }
}

/// A completed write into a known, exclusive portion of the visible buffer.
/// The caller separately ties the destination to the backing allocation.
#[logic(open)]
pub fn wrote(a: Alias<Buffer>, before: Image, start: Int, data: &[u8], after: Image) -> bool {
    pearlite! {
        valid(before) && a.instance == before.instance && after.instance == before.instance
        && after.revision == before.revision + 1 && after.length == before.length
        && after.bytes.len() == before.bytes.len()
        && 0 <= start && start + data@.len() <= before.length
        && (forall<i: Int> 0 <= i && i < after.bytes.len() ==>
            after.bytes[i] == (if start <= i && i < start + data@.len() {
                Some(data@[i - start])
            } else { before.bytes[i] }))
    }
}

/// A live, initialized prefix obtained via a real borrow. The caller must
/// tie base to the successful IBufferByteAccess result for this revision.
#[logic(open)]
pub fn permitted_prefix(
    a: Alias<Buffer>,
    b: Image,
    base: *mut u8,
    permission: &Perm<*const [u8]>,
) -> bool {
    pearlite! {
        valid(b) && a.instance == b.instance && !base.is_null_logic()
        && base as *const u8 == (*permission.ward()).thin()
        && b.length == permission.val_unsized()@.len()
        && (forall<i: Int> 0 <= i && i < b.length ==>
            b.bytes[i] == Some(permission.val_unsized()@[i]))
    }
}

/// Bind one FromBuffer reader to an immutable source revision. The client
/// freezes every alias until successful close or independent release.
pub struct Cursor {
    pub reader: Alias<DataReader>,
    pub source: Image,
    pub position: Int,
    pub open: bool,
}

#[logic(open)]
pub fn readable(r: Cursor) -> bool {
    pearlite! {
        r.open && r.reader.instance >= 0 && valid(r.source)
        && 0 <= r.position && r.position <= r.source.length
        && (forall<i: Int> 0 <= i && i < r.source.length ==> r.source.bytes[i] != None)
    }
}

/// Use only with a successful FromBuffer call for this image.
#[logic(open)]
pub fn from_buffer(a: Alias<Buffer>, b: Image, reader: DataReader, r: Cursor) -> bool {
    pearlite! {
        readable(r) && r.position == 0 && r.source == b && a.instance == b.instance
        && r.reader.reference == reader && r.reader.instance != b.instance
    }
}

#[logic(open)]
pub fn remaining(r: Cursor) -> Int {
    pearlite! { r.source.length - r.position }
}

/// A successful UnconsumedBufferLength on a matching reader alias.
#[logic(open)]
pub fn unconsumed(a: Alias<DataReader>, r: Cursor, count: u32) -> bool {
    pearlite! { readable(r) && a.instance == r.reader.instance && count@ == remaining(r) }
}

/// Common successful read transition with no reload, detach or concurrent calls.
#[logic(open)]
pub fn consumed(before: Cursor, count: Int, after: Cursor) -> bool {
    pearlite! {
        readable(before) && 0 <= count && count <= remaining(before)
        && after.open && after.reader == before.reader && after.source == before.source
        && after.position == before.position + count
    }
}

#[logic(open)]
pub fn read_byte(before: Cursor, outcome: WinResult<u8>, next: Option<Cursor>) -> bool {
    pearlite! {
        match (outcome, next) {
            (Ok(x), Some(after)) => consumed(before, 1, after)
                && before.source.bytes[before.position] == Some(x),
            (Err(_), None) => readable(before),
            _ => false,
        }
    }
}

/// The Rust projection converts the destination length to u32 before the call.
/// Failure grants no facts about output bytes or the new cursor.
#[logic(open, prophetic)]
pub fn read_bytes(
    before: Cursor,
    dst: &mut [u8],
    outcome: WinResult<()>,
    next: Option<Cursor>,
) -> bool {
    pearlite! {
        (*dst)@.len() <= u32::MAX@
        && match (outcome, next) {
            (Ok(()), Some(after)) => consumed(before, (*dst)@.len(), after)
                && (^dst)@.len() == (*dst)@.len()
                && (forall<i: Int> 0 <= i && i < (*dst)@.len() ==>
                    before.source.bytes[before.position + i] == Some((^dst)@[i])),
            (Err(_), None) => readable(before),
            _ => false,
        }
    }
}

/// Successful Close retires this reader's cursor for every alias.
#[logic(open)]
pub fn closed(before: Cursor, after: Cursor) -> bool {
    pearlite! {
        readable(before) && !after.open && before.reader == after.reader
        && before.source == after.source && before.position == after.position
    }
}

#[logic(open)]
#[requires(set_length(a, before, n, Ok(()), Some(after)))]
#[requires(a.instance == alias.instance && observed(alias, after, cap, length))]
#[ensures(length == n && cap@ == before.bytes.len())]
pub fn length_visible_to_alias(
    a: Alias<Buffer>,
    alias: Alias<Buffer>,
    before: Image,
    after: Image,
    n: u32,
    cap: u32,
    length: u32,
) {
}

#[logic(open)]
#[requires(n@ > before.bytes.len())]
#[ensures(!set_length(a, before, n, Ok(()), Some(after)))]
pub fn over_capacity_rejected(a: Alias<Buffer>, before: Image, n: u32, after: Image) {}

#[logic(open)]
#[requires(set_length(a, before, n, Ok(()), Some(after)))]
#[requires(before.length <= i && i < n@)]
#[ensures(after.bytes[i] == None)]
pub fn length_cannot_initialize(a: Alias<Buffer>, before: Image, n: u32, after: Image, i: Int) {}

#[logic(open)]
#[requires(read_byte(before, Ok(x), Some(after)))]
#[ensures(remaining(after) == remaining(before) - 1 && 0 <= remaining(after))]
pub fn byte_consumes_one(before: Cursor, x: u8, after: Cursor) {}

#[logic(open)]
#[requires(remaining(before) == 0)]
#[ensures(!read_byte(before, Ok(x), Some(after)))]
pub fn read_past_end_excluded(before: Cursor, x: u8, after: Cursor) {}
