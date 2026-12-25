//! Proof-only snapshots. The client correlates slots, permissions, observations
//! and successful native operations. None of these relations creates a Perm.
use super::resource::{Slot, retire, within};
use core::ffi::c_void;
use creusot_std::{prelude::*, std::ptr::PointerExt};
use windows::Win32::{
    Foundation::{HANDLE, HGLOBAL, HLOCAL},
    Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_MODE, FILE_SHARE_READ, FILE_SHARE_WRITE},
    System::Memory::{
        GLOBAL_ALLOC_FLAGS, GMEM_MOVEABLE, GMEM_ZEROINIT, HEAP_FLAGS, HEAP_REALLOC_IN_PLACE_ONLY,
        HEAP_ZERO_MEMORY, LMEM_MOVEABLE, LMEM_ZEROINIT, LOCAL_ALLOC_FLAGS,
        MEMORY_MAPPED_VIEW_ADDRESS,
    },
    System::SystemServices::{LMEM_INVALID_HANDLE, LMEM_LOCKCOUNT},
    System::WindowsProgramming::{GMEM_INVALID_HANDLE, GMEM_LOCKCOUNT},
};

/// One entry per requested byte. None records the absence of a readable
/// value. Padding and allocator metadata lie outside this sequence.
pub struct HeapBlock {
    pub heap: Slot<HANDLE>,
    pub block: Slot<*mut c_void>,
    /// Independently established original block extent for the next resize.
    /// No client read or initialization rights follow from this size.
    pub extent: Int,
    pub bytes: Seq<Option<u8>>,
}

#[logic(open)]
pub fn live_heap_block(b: HeapBlock) -> bool {
    pearlite! {
        b.heap.live && b.heap.generation >= 0
        && !b.heap.raw.0.is_null_logic() && b.heap.raw.0.addr_logic() != usize::MAX
        && b.block.live && b.block.generation >= 0 && !b.block.raw.is_null_logic()
        && b.block.authority == b.heap.authority
        && b.bytes.len() <= b.extent && b.extent <= usize::MAX@
        && b.block.raw.addr_logic()@ + b.extent <= usize::MAX@ + 1
    }
}

#[logic(open)]
pub fn heap_zeroing(flags: HEAP_FLAGS) -> bool {
    pearlite! { (flags.0 & HEAP_ZERO_MEMORY.0) != 0u32 }
}

#[logic(open)]
pub fn initial_bytes(bytes: Seq<Option<u8>>, zero: bool) -> bool {
    pearlite! {
        forall<i: Int> 0 <= i && i < bytes.len() ==>
            bytes[i] == (if zero { Some(0u8) } else { None })
    }
}

/// Fresh successful HeapAlloc, before any client writes.
#[logic(open)]
pub fn heap_allocated(
    heap: Slot<HANDLE>,
    flags: HEAP_FLAGS,
    size: usize,
    returned: *mut c_void,
    b: HeapBlock,
) -> bool {
    pearlite! {
        live_heap_block(b) && b.heap == heap && b.block.raw == returned
        && b.bytes.len() == size@ && initial_bytes(b.bytes, heap_zeroing(flags))
    }
}

/// Model an ordinary HeapReAlloc return under exclusive access. Renew the
/// allocation generation even when its address is unchanged. For failure,
/// the previous block, its contents and its generation all survive.
/// Zeroing starts at the established old extent. If that exceeds the old
/// requested length, the intervening bytes are conservatively unknown.
#[logic(open)]
pub fn heap_resized(
    before: HeapBlock,
    flags: HEAP_FLAGS,
    size: usize,
    returned: *mut c_void,
    after: HeapBlock,
) -> bool {
    pearlite! {
        live_heap_block(before)
        && (if returned.is_null_logic() {
            after == before
        } else {
            live_heap_block(after) && after.heap == before.heap
            && after.block.raw == returned && after.block.generation > before.block.generation
            && ((flags.0 & HEAP_REALLOC_IN_PLACE_ONLY.0) != 0u32 ==>
                returned.addr_logic() == before.block.raw.addr_logic())
            && after.bytes.len() == size@
            && (forall<i: Int> 0 <= i && i < size@ && i < before.bytes.len() ==>
                after.bytes[i] == before.bytes[i])
            && (forall<i: Int> before.bytes.len() <= i && i < before.extent && i < size@ ==>
                after.bytes[i] == None)
            && (forall<i: Int> before.extent <= i && i < size@ ==>
                after.bytes[i] == (if heap_zeroing(flags) { Some(0u8) } else { None }))
        })
    }
}

#[logic(open)]
#[requires(heap_resized(before, flags, size, returned, after) && heap_zeroing(flags))]
#[requires(!returned.is_null_logic() && before.extent <= i && i < size@)]
#[ensures(i < after.bytes.len() && after.bytes[i] == Some(0u8))]
pub fn heap_growth_zeroes_tail(
    before: HeapBlock,
    flags: HEAP_FLAGS,
    size: usize,
    returned: *mut c_void,
    after: HeapBlock,
    i: Int,
) {
}

/// A successful HeapFree must match the allocating heap's instance.
#[logic(open)]
pub fn heap_freed(b: HeapBlock, heap: Slot<HANDLE>, retired: Slot<*mut c_void>) -> bool {
    pearlite! { live_heap_block(b) && b.heap == heap && retire(b.block, retired) }
}

/// Local and global allocations use distinct handle types. Keep requested
/// bytes separate from the observed size, which may be rounded up. Address
/// records the current client-visible base, absent between movable locks.
pub struct LegacyBlock<T> {
    pub handle: Slot<T>,
    pub movable: bool,
    pub discarded: bool,
    pub locks: Int,
    pub address: Option<*mut c_void>,
    pub capacity: Int,
    pub bytes: Seq<Option<u8>>,
}

#[logic(open)]
pub fn legacy_state<T>(b: LegacyBlock<T>) -> bool {
    pearlite! {
        b.handle.live && b.handle.generation >= 0 && 0 <= b.locks && b.locks <= u8::MAX@
        && b.bytes.len() <= b.capacity && b.capacity <= usize::MAX@
        && (!b.movable ==> b.locks == 0 && !b.discarded)
        && (b.discarded ==> b.capacity == 0 && b.locks == 0)
        && (b.locks > 0 ==> b.capacity > 0)
        && (match b.address {
            None => b.movable && b.locks == 0,
            Some(p) => (!b.movable || b.locks > 0) && !p.is_null_logic()
                && p.addr_logic()@ + b.capacity <= usize::MAX@ + 1,
        })
    }
}

/// Match a successful GlobalFlags observation in the current lifetime.
/// The high bits can also contain allocation flags.
#[logic(open)]
pub fn global_count(b: LegacyBlock<HGLOBAL>, h: Slot<HGLOBAL>, flags: u32) -> bool {
    pearlite! {
        legacy_state(b) && b.handle == h && flags != GMEM_INVALID_HANDLE
        && (flags & GMEM_LOCKCOUNT)@ == b.locks
    }
}

/// LocalFlags uses the local handle and its own failure sentinel.
#[logic(open)]
pub fn local_count(b: LegacyBlock<HLOCAL>, h: Slot<HLOCAL>, flags: u32) -> bool {
    pearlite! {
        legacy_state(b) && b.handle == h && flags != LMEM_INVALID_HANDLE
        && (flags & LMEM_LOCKCOUNT)@ == b.locks
    }
}

#[logic(open)]
pub fn fresh_block<T>(
    b: LegacyBlock<T>,
    raw: *mut c_void,
    size: usize,
    movable: bool,
    zero: bool,
) -> bool {
    pearlite! {
        legacy_state(b) && !raw.is_null_logic() && raw.addr_logic() != usize::MAX
        && b.movable == movable && b.locks == 0 && b.discarded == (movable && size@ == 0)
        && (!movable ==> b.address == Some(raw))
        && b.bytes.len() == size@ && initial_bytes(b.bytes, zero)
    }
}

#[logic(open)]
pub fn global_allocated(
    b: LegacyBlock<HGLOBAL>,
    flags: GLOBAL_ALLOC_FLAGS,
    size: usize,
    returned: HGLOBAL,
) -> bool {
    pearlite! {
        b.handle.raw == returned && fresh_block(b, returned.0, size,
            (flags.0 & GMEM_MOVEABLE.0) != 0u32, (flags.0 & GMEM_ZEROINIT.0) != 0u32)
    }
}

#[logic(open)]
pub fn local_allocated(
    b: LegacyBlock<HLOCAL>,
    flags: LOCAL_ALLOC_FLAGS,
    size: usize,
    returned: HLOCAL,
) -> bool {
    pearlite! {
        b.handle.raw == returned && fresh_block(b, returned.0, size,
            (flags.0 & LMEM_MOVEABLE.0) != 0u32, (flags.0 & LMEM_ZEROINIT.0) != 0u32)
    }
}

#[logic(open)]
pub fn unchanged_storage<T>(a: LegacyBlock<T>, b: LegacyBlock<T>) -> bool {
    pearlite! {
        legacy_state(a) && legacy_state(b) && a.handle == b.handle
        && a.capacity == b.capacity && a.bytes == b.bytes
        && a.movable == b.movable && a.discarded == b.discarded
    }
}

/// A successful GlobalLock or LocalLock below saturation. At the maximum
/// count a non-null pointer does not justify another unlock obligation.
/// Fixed memory retains its original address and lock count of zero.
#[logic(open)]
pub fn legacy_lock<T>(a: LegacyBlock<T>, ptr: *mut c_void, b: LegacyBlock<T>) -> bool {
    pearlite! {
        unchanged_storage(a, b) && !a.discarded && a.capacity > 0 && b.address == Some(ptr)
        && (a.address != None ==> a.address == b.address)
        && b.locks == (if a.movable { a.locks + 1 } else { 0 })
    }
}

#[logic(open)]
#[requires(a.movable && (a.locks == GMEM_LOCKCOUNT@ || a.locks == LMEM_LOCKCOUNT@))]
#[ensures(!legacy_lock(a, ptr, b))]
pub fn no_extra_lock_at_limit<T>(a: LegacyBlock<T>, ptr: *mut c_void, b: LegacyBlock<T>) {}

/// Successful movable unlock. Zero with NO_ERROR is the last unlock.
/// Fixed LocalUnlock and GlobalUnlock have different native return rules.
#[logic(open)]
pub fn movable_unlock<T>(a: LegacyBlock<T>, still_locked: bool, b: LegacyBlock<T>) -> bool {
    pearlite! {
        unchanged_storage(a, b) && a.movable && a.locks > 0 && b.locks == a.locks - 1
        && still_locked == (b.locks > 0)
        && b.address == (if still_locked { a.address } else { None })
    }
}

#[logic(open)]
#[requires(a.discarded)]
#[ensures(!legacy_lock(a, ptr, b))]
pub fn discarded_cannot_lock<T>(a: LegacyBlock<T>, ptr: *mut c_void, b: LegacyBlock<T>) {}

#[logic(open)]
#[requires(movable_unlock(a, still_locked, b) && a.locks == 1)]
#[ensures(!still_locked && b.address == None && b.locks == 0)]
pub fn final_unlock_revokes_address<T>(a: LegacyBlock<T>, still_locked: bool, b: LegacyBlock<T>) {}

/// A view is an independent resource. Closing the mapping handle leaves
/// existing views mapped. Record the source slot at the instant of mapping.
pub struct MappedView {
    pub source: Slot<HANDLE>,
    pub base: Slot<*mut c_void>,
    pub maximum: Int,
    pub offset: Int,
    pub length: Int,
}

/// MapViewOfFile success for a data section. Supply the actual maximum and
/// system allocation granularity. A zero requested length maps the suffix.
#[logic(open)]
pub fn view_mapped(
    view: MappedView,
    high: u32,
    low: u32,
    requested: usize,
    granularity: Int,
    returned: MEMORY_MAPPED_VIEW_ADDRESS,
) -> bool {
    pearlite! {
        view.source.live && view.base.live && view.base.raw == returned.Value
        && !view.source.raw.0.is_null_logic() && view.source.raw.0.addr_logic() != usize::MAX
        && !returned.Value.is_null_logic() && view.source.authority == view.base.authority
        && view.source.generation >= 0 && view.base.generation >= 0
        && view.maximum <= u64::MAX@ && view.offset == high@ * (u32::MAX@ + 1) + low@
        && granularity > 0 && view.offset % granularity == 0
        && view.length == (if requested@ == 0 { view.maximum - view.offset } else { requested@ })
        && view.length > 0 && within(view.maximum, view.offset, view.length)
        && returned.Value.addr_logic()@ + view.length <= usize::MAX@ + 1
    }
}

#[logic(open)]
#[requires(within(view.maximum, view.offset, view.length))]
#[requires(within(view.length, start, count))]
#[ensures(within(view.maximum, view.offset + start, count))]
pub fn mapping_range_in_bounds(view: MappedView, start: Int, count: Int) {}

/// Successful UnmapViewOfFile consumes the original view base, never an
/// interior pointer. The creating handle may have closed in the meantime.
#[logic(open)]
pub fn unmapped(
    view: MappedView,
    base: MEMORY_MAPPED_VIEW_ADDRESS,
    retired: Slot<*mut c_void>,
) -> bool {
    pearlite! { !base.Value.is_null_logic() && view.base.raw == base.Value && retire(view.base, retired) }
}

/// Snapshot of the effective sharing categories of one ordinary file open.
/// The client resolves generic rights and classifies data and delete access.
/// Exclude devices and writable section constraints. Metadata alone uses no category.
pub struct FileOpen {
    pub reads: bool,
    pub writes: bool,
    pub deletes: bool,
    pub share: FILE_SHARE_MODE,
}

#[logic(open)]
pub fn share_request(open: FileOpen) -> bool {
    pearlite! {
        (open.share.0 & (FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)) == open.share.0
    }
}

/// The mode grants every category requested by the other open.
#[logic(open)]
pub fn permits_open(mode: FILE_SHARE_MODE, other: FileOpen) -> bool {
    pearlite! {
        share_request(other)
        && (other.reads ==> (mode.0 & FILE_SHARE_READ.0) != 0u32)
        && (other.writes ==> (mode.0 & FILE_SHARE_WRITE.0) != 0u32)
        && (other.deletes ==> (mode.0 & FILE_SHARE_DELETE.0) != 0u32)
    }
}

#[logic(open)]
pub fn metadata_only(open: FileOpen) -> bool {
    pearlite! { !open.reads && !open.writes && !open.deletes }
}

/// Both directions of the file share check must hold, even across processes.
/// An open requesting no data, execute or delete access neither denies nor
/// requires any category. Attributes alone do not participate in this check.
#[logic(open)]
pub fn compatible_opens(a: FileOpen, b: FileOpen) -> bool {
    pearlite! {
        share_request(a) && share_request(b)
        && (metadata_only(a) || metadata_only(b)
            || (permits_open(a.share, b) && permits_open(b.share, a)))
    }
}

/// Evaluate against a complete, stable snapshot for one file identity.
#[logic(open)]
pub fn shares_with_all(existing: Seq<FileOpen>, new_open: FileOpen) -> bool {
    pearlite! {
        share_request(new_open)
        && (forall<i: Int> 0 <= i && i < existing.len() ==> compatible_opens(existing[i], new_open))
    }
}

/// Offering permissive sharing cannot overcome an existing conflicting open.
#[logic(open)]
#[requires(0 <= i && i < existing.len() && !permits_open(existing[i].share, new_open))]
#[requires(!metadata_only(existing[i]) && !metadata_only(new_open))]
#[ensures(!shares_with_all(existing, new_open))]
pub fn sharing_conflict(existing: Seq<FileOpen>, i: Int, new_open: FileOpen) {}

#[logic(open)]
#[requires(share_request(a) && share_request(b) && metadata_only(b))]
#[ensures(compatible_opens(a, b) && compatible_opens(b, a))]
pub fn attributes_do_not_conflict(a: FileOpen, b: FileOpen) {}
