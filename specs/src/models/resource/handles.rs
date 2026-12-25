//! Snapshots of real, duplicable kernel handles in a consistent client history.
//! The caller supplies process and object identities, never recycled numeric IDs.
use super::{Slot, kernel_close, same_instance};
use creusot_std::{prelude::*, std::ptr::PointerExt};
use windows::Win32::Foundation::{
    DUPLICATE_CLOSE_SOURCE, DUPLICATE_HANDLE_OPTIONS, DUPLICATE_SAME_ACCESS, HANDLE,
    HANDLE_FLAG_INHERIT, HANDLE_FLAG_PROTECT_FROM_CLOSE, HANDLE_FLAGS,
};

/// Access is the granted mask after object-specific access mapping.
pub struct Entry {
    pub slot: Slot<HANDLE>,
    pub object: Int,
    pub access: u32,
    pub inherit: bool,
    pub protected: bool,
}

#[logic(open)]
pub fn open_entry(e: Entry) -> bool {
    pearlite! {
        e.slot.live && 0 <= e.slot.generation && 0 <= e.slot.authority && 0 <= e.object
        && !e.slot.raw.0.is_null_logic() && e.slot.raw.0.addr_logic() != usize::MAX
    }
}

/// Process-local lookup key, deliberately ignoring generation and provenance.
#[logic(open)]
pub fn same_key(a: Entry, b: Entry) -> bool {
    pearlite! {
        a.slot.authority == b.slot.authority &&
        a.slot.raw.0.addr_logic() == b.slot.raw.0.addr_logic()
    }
}

#[logic(open)]
pub fn same_grant(a: Entry, b: Entry) -> bool {
    pearlite! {
        same_instance(a.slot, b.slot) && a.object == b.object && a.access == b.access
    }
}

/// One of the four combinations of the two documented handle flags.
#[logic(open)]
pub fn attributes(word: u32, inherit: bool, protected: bool) -> bool {
    pearlite! {
        word@ == (if inherit { HANDLE_FLAG_INHERIT.0@ } else { 0 })
               + (if protected { HANDLE_FLAG_PROTECT_FROM_CLOSE.0@ } else { 0 })
    }
}

/// Successful SetHandleInformation. Only selected attributes change.
#[logic(open)]
pub fn set_attributes(before: Entry, mask: u32, flags: HANDLE_FLAGS, after: Entry) -> bool {
    pearlite! {
        open_entry(before) && same_grant(before, after) && after.slot.live &&
        (exists<i: bool, p: bool, x: bool, y: bool>
            attributes(mask, i, p) && attributes(flags.0, x, y)
            && after.inherit == (if i { x } else { before.inherit })
            && after.protected == (if p { y } else { before.protected }))
    }
}

/// Retain the identity and attributes of this entry in the history after close.
#[logic(open)]
pub fn close(before: Entry, after: Entry) -> bool {
    pearlite! {
        open_entry(before) && !before.protected && kernel_close(before.slot, after.slot)
        && same_grant(before, after) && before.inherit == after.inherit
        && before.protected == after.protected
    }
}

/// Exact documented options. Undocumented combinations have no transition.
#[logic(open)]
pub fn options(flags: DUPLICATE_HANDLE_OPTIONS, close_source: bool, same_access: bool) -> bool {
    pearlite! {
        flags.0@ == (if close_source { DUPLICATE_CLOSE_SOURCE.0@ } else { 0 })
                  + (if same_access { DUPLICATE_SAME_ACCESS.0@ } else { 0 })
    }
}

/// Disposition of a valid source even when duplication fails. Excludes pseudo
/// handles, protected close attempts and failures before processing the source.
#[logic(open)]
pub fn source_disposition(source: Entry, close_source: bool, after: Entry) -> bool {
    pearlite! {
        if close_source { close(source, after) } else { open_entry(source) && source == after }
    }
}

/// Successful DuplicateHandle with an observed output. Require freshness
/// against the rest of the target process history separately.
#[logic(open)]
pub fn duplicate(
    source: Entry,
    flags: DUPLICATE_HANDLE_OPTIONS,
    target_process: Int,
    inherit: bool,
    after: Entry,
    target: Entry,
) -> bool {
    pearlite! {
        open_entry(target) && target.slot.authority == target_process
        && source.object == target.object && target.inherit == inherit
        && (exists<retire_source: bool, same_access: bool>
            options(flags, retire_source, same_access)
            && source_disposition(source, retire_source, after)
            && (same_access ==> source.access == target.access)
            && (same_key(source, target) ==>
                retire_source && source.slot.generation < target.slot.generation))
    }
}

/// A same-process duplicate can immediately reuse the numeric value. Neither
/// this case nor a cross-process alias revives the original slot.
#[logic(open)]
#[requires(duplicate(source, flags, process, inherit, after, target))]
#[ensures(!same_instance(source.slot, target.slot))]
#[ensures(same_key(source, target) ==> !after.slot.live)]
pub fn duplicate_has_distinct_lifetime(
    source: Entry,
    flags: DUPLICATE_HANDLE_OPTIONS,
    process: Int,
    inherit: bool,
    after: Entry,
    target: Entry,
) {
}

#[logic(open)]
#[requires(duplicate(source, DUPLICATE_SAME_ACCESS, process, inherit, after, target))]
#[ensures(source == after && after.slot.live)]
#[ensures(source.access == target.access && !same_key(source, target))]
pub fn duplicate_keeps_access(
    source: Entry,
    process: Int,
    inherit: bool,
    after: Entry,
    target: Entry,
) {
}

#[logic(open)]
#[requires(set_attributes(before, HANDLE_FLAG_PROTECT_FROM_CLOSE.0, HANDLE_FLAG_PROTECT_FROM_CLOSE, after))]
#[ensures(after.inherit == before.inherit && !close(after, closed))]
pub fn protection_blocks_close(before: Entry, after: Entry, closed: Entry) {}
