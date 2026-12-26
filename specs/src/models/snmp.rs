//! WinSNMP observations. Clients supply genuine events, contents, access
//! permissions, fresh generations and a consistent history of live sessions.
//! The relations only describe successful operations unless stated otherwise.

use super::resource::{Slot, retire, same_instance};
use creusot_std::{prelude::*, std::ptr::PointerExt};

/// Project an OID onto the prefix used by SnmpOidCompare. Zero requests
/// the complete object identifier. A strict prefix sorts before its extension.
#[logic(open)]
pub fn prefix(oid: Seq<u32>, maxlen: u32) -> Seq<u32> {
    pearlite! {
        if maxlen@ == 0 || oid.len() <= maxlen@ { oid } else { oid[..maxlen@] }
    }
}

#[logic(open)]
pub fn precedes(a: Seq<u32>, b: Seq<u32>) -> bool {
    pearlite! {
        (a.len() < b.len() && a == b[..a.len()])
        || (exists<i: Int> 0 <= i && i < a.len() && i < b.len()
            && a[..i] == b[..i] && a[i]@ < b[i]@)
    }
}

/// On success the comparison goes into the output integer. Only its sign
/// is specified. Zero-length OIDs are permitted here.
#[logic(open)]
pub fn compared(a: Seq<u32>, b: Seq<u32>, maxlen: u32, order: i32) -> bool {
    pearlite! {
        a.len() <= 128 && b.len() <= 128 && maxlen@ < 128
        && (order@ == 0) == (prefix(a, maxlen) == prefix(b, maxlen))
        && (order@ < 0) == precedes(prefix(a, maxlen), prefix(b, maxlen))
        && (order@ > 0) == precedes(prefix(b, maxlen), prefix(a, maxlen))
    }
}

/// An owned, nonempty WinSNMP output descriptor. The slot denotes the
/// backing allocation in a given generation. It is separate from the
/// caller's storage for the descriptor itself.
pub struct Descriptor {
    pub allocation: Slot<*const u8>,
    pub syntax: u32,
    pub count: u32,
}

#[logic(open)]
pub fn owned(d: Descriptor) -> bool {
    pearlite! {
        d.allocation.live && d.allocation.generation >= 0
        && !d.allocation.raw.is_null_logic() && 0 < d.count@
        && (if d.syntax@ == 6 {
            d.count@ <= 128 && d.allocation.raw.addr_logic()@ % 4 == 0
            && d.allocation.raw.addr_logic()@ + d.count@ * 4 <= usize::MAX@ + 1
        } else {
            (d.syntax@ == 3 || d.syntax@ == 4 || d.syntax@ == 64
                || d.syntax@ == 68 || d.syntax@ == 69)
            && d.allocation.raw.addr_logic()@ + d.count@ <= usize::MAX@ + 1
        })
    }
}

/// SnmpEncodeMsg returns the size of the newly allocated octet string.
/// A subsequent SnmpDecodeMsg may consume only a prefix of that message.
#[logic(open)]
pub fn encoded(d: Descriptor, written: u32) -> bool {
    pearlite! { owned(d) && d.syntax@ == 4 && written == d.count }
}

#[logic(open)]
pub fn decoded(input: Seq<u8>, consumed: u32) -> bool {
    pearlite! { input.len() <= u32::MAX@ && 0 < consumed@ && consumed@ <= input.len() }
}

/// SnmpOidCopy allocates an independent sequence of 32-bit subidentifiers.
/// The raw function's return count is in components.
#[logic(open)]
pub fn oid_copy(source: Seq<u32>, d: Descriptor, copy: Seq<u32>, written: u32) -> bool {
    pearlite! {
        owned(d) && d.syntax@ == 6 && source == copy
        && written@ == source.len() && written == d.count
    }
}

/// Pair a successful SnmpFreeDescriptor with its original syntax and
/// allocation. The client independently establishes ownership and provenance.
#[logic(open)]
pub fn freed(d: Descriptor, syntax: u32, allocation: Slot<*const u8>, next: Descriptor) -> bool {
    pearlite! {
        owned(d) && syntax == d.syntax && allocation == d.allocation
        && retire(d.allocation, next.allocation)
        && next.syntax == d.syntax && next.count == d.count
    }
}

#[logic(open)]
#[requires(freed(d, syntax, allocation, next))]
#[ensures(!owned(next) && same_instance(d.allocation, next.allocation))]
pub fn released_once(d: Descriptor, syntax: u32, allocation: Slot<*const u8>, next: Descriptor) {}

/// A copied name and a logical SNMP value. None represents SNMP_SYNTAX_NULL.
/// T can preserve the client's full syntax tag and associated payload.
pub struct Binding<T> {
    pub name: Seq<u32>,
    pub value: Option<T>,
}

/// One list associated with a live session. Each operation carries both
/// identities, even when the raw API takes only the list handle.
pub struct Bindings<T> {
    pub session: Slot<isize>,
    pub list: Slot<isize>,
    pub entries: Seq<Binding<T>>,
}

#[logic(open)]
pub fn held<T>(l: Bindings<T>) -> bool {
    pearlite! {
        l.session.live && l.session.raw@ != 0 && l.session.generation >= 0
        && l.list.live && l.list.raw@ != 0 && l.list.generation >= 0
        && l.list.authority == l.session.authority
        && l.entries.len() <= u32::MAX@
        && (forall<i: Int> 0 <= i && i < l.entries.len() ==>
            0 < l.entries[i].name.len() && l.entries[i].name.len() <= 128)
    }
}

/// A null name creates an empty list. A present name creates one entry.
#[logic(open)]
pub fn created<T>(
    session: Slot<isize>,
    first: Option<Binding<T>>,
    raw: isize,
    l: Bindings<T>,
) -> bool {
    pearlite! {
        held(l) && l.session == session && l.list.raw == raw
        && match first {
            None => l.entries.len() == 0,
            Some(binding) => l.entries == Seq::singleton(binding),
        }
    }
}

/// A duplicate has identical contents with its own lifetime.
#[logic(open)]
pub fn duplicated<T>(l: Bindings<T>, target: Slot<isize>, raw: isize, copy: Bindings<T>) -> bool {
    pearlite! {
        held(l) && held(copy) && copy.session == target && copy.list.raw == raw
        && !same_instance(l.list, copy.list) && copy.entries == l.entries
    }
}

/// The zero count of an empty list is ambiguous without independent evidence
/// of successful completion of SnmpCountVbl.
#[logic(open)]
pub fn counted<T>(l: Bindings<T>, n: u32) -> bool {
    pearlite! { held(l) && n@ == l.entries.len() }
}

#[logic(open)]
pub fn fetched<T>(l: Bindings<T>, index: u32, item: Binding<T>) -> bool {
    pearlite! {
        held(l) && 0 < index@ && index@ <= l.entries.len() && l.entries[index@ - 1] == item
    }
}

/// For SnmpSetVb, index zero appends. Other indices update in place.
/// An absent name keeps the old name and requires a supplied value.
#[logic(open)]
pub fn assigned<T>(
    l: Bindings<T>,
    index: u32,
    supplied_name: bool,
    item: Binding<T>,
    returned: u32,
    next: Bindings<T>,
) -> bool {
    pearlite! {
        held(l) && held(next) && next.session == l.session && next.list == l.list
        && (if index@ == 0 {
            supplied_name && returned@ == l.entries.len() + 1
            && next.entries.len() == returned@
            && next.entries == l.entries.concat(Seq::singleton(item))
        } else {
            index@ <= l.entries.len() && returned == index
            && (supplied_name || (item.value != None && l.entries[index@ - 1].name == item.name))
            && next.entries.len() == l.entries.len()
            && next.entries == l.entries.set(index@ - 1, item)
        })
    }
}

/// Deletion shifts the suffix left, including when removing the final entry.
#[logic(open)]
pub fn deleted<T>(l: Bindings<T>, index: u32, next: Bindings<T>) -> bool {
    pearlite! {
        held(l) && held(next) && next.session == l.session && next.list == l.list
        && 0 < index@ && index@ <= l.entries.len()
        && next.entries.len() + 1 == l.entries.len()
        && next.entries == l.entries.removed(index@ - 1)
    }
}

/// SnmpFreeVbl retires the handle independently of the session.
#[logic(open)]
pub fn released<T>(l: Bindings<T>, next: Bindings<T>) -> bool {
    pearlite! {
        held(l) && next.session == l.session && retire(l.list, next.list)
        && next.entries.len() == 0
    }
}

#[logic(open)]
#[requires(assigned(l, 0u32, true, item, returned, next))]
#[ensures(returned@ == l.entries.len() + 1 && counted(next, returned))]
pub fn append_reports_new_count<T>(
    l: Bindings<T>,
    item: Binding<T>,
    returned: u32,
    next: Bindings<T>,
) {
}

#[logic(open)]
#[requires(counted(l, 1u32))]
#[requires(deleted(l, 1u32, next))]
#[ensures(counted(next, 0u32) && next.list == l.list && next.list.live)]
pub fn last_delete_keeps_handle<T>(l: Bindings<T>, next: Bindings<T>) {}

#[logic(open)]
#[requires(released(l, next))]
#[ensures(!held(next) && next.session.live && !released(next, later))]
pub fn free_list_once<T>(l: Bindings<T>, next: Bindings<T>, later: Bindings<T>) {}
