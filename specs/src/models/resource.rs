//! Proof-only relations for clients carrying permissions and resource histories.
//! Values of these types describe observations, never authoritative ownership.
//! See docs/resource-models.md for the evidence required at each boundary.

pub mod com;
pub mod handles;
pub mod overlapped;

use creusot_std::{
    ghost::Perm,
    prelude::*,
    std::ptr::{PointerExt, SlicePointerExt},
};
use windows::{
    Win32::{
        Foundation::HANDLE,
        Globalization::{
            HIGH_SURROGATE_END, HIGH_SURROGATE_START, LOW_SURROGATE_END, LOW_SURROGATE_START,
        },
        Networking::WinSock::{SD_BOTH, SD_RECEIVE, SD_SEND, SOCKET, WINSOCK_SHUTDOWN_HOW, WSABUF},
        Storage::FileSystem::{FILE_END_OF_FILE_INFO, FILE_STANDARD_INFO},
        System::{
            IO::{OVERLAPPED, OVERLAPPED_ENTRY},
            Memory::MEMORY_BASIC_INFORMATION,
            Threading::PROCESS_INFORMATION,
        },
    },
    core::{IUnknown, PCSTR, PCWSTR, PWSTR},
};

/// A half-open subrange, in elements of the same kind as capacity.
/// Empty suffixes are admissible. All arithmetic here is mathematical.
#[logic(open)]
pub fn within(capacity: Int, start: Int, count: Int) -> bool {
    pearlite! { 0 <= start && 0 <= count && start + count <= capacity }
}

/// Rebase a subrange without exceeding the original capacity.
#[logic(open)]
#[requires(within(capacity, base, size) && within(size, offset, count))]
#[ensures(within(capacity, base + offset, count))]
pub fn rebase(capacity: Int, base: Int, size: Int, offset: Int, count: Int) {}

/// Relative byte bounds only. A region observation conveys no access rights.
#[logic(open)]
pub fn region_contains(region: &MEMORY_BASIC_INFORMATION, offset: Int, bytes: Int) -> bool {
    pearlite! { within(region.RegionSize@, offset, bytes) }
}

/// Extent of the first terminated sequence, excluding its final zero.
/// This says nothing about code page validity.
#[logic(open)]
pub fn byte_z_at(bytes: &[u8], end: Int) -> bool {
    pearlite! {
        within(bytes@.len(), end, 1) && bytes@[end]@ == 0
        && (forall<i: Int> 0 <= i && i < end ==> bytes@[i]@ != 0)
    }
}

/// A terminated sequence of Windows code units may have unpaired surrogates.
#[logic(open)]
pub fn wide_z_at(units: &[u16], end: Int) -> bool {
    pearlite! {
        within(units@.len(), end, 1) && units@[end]@ == 0
        && (forall<i: Int> 0 <= i && i < end ==> units@[i]@ != 0)
    }
}

#[logic(open)]
pub fn high_surrogate(u: u16) -> bool {
    pearlite! { HIGH_SURROGATE_START@ <= u@ && u@ <= HIGH_SURROGATE_END@ }
}

#[logic(open)]
pub fn low_surrogate(u: u16) -> bool {
    pearlite! { LOW_SURROGATE_START@ <= u@ && u@ <= LOW_SURROGATE_END@ }
}

/// Every surrogate has a complementary neighbour inside the prefix.
/// Explicit lengths permit embedded NULs and a count of zero.
#[logic(open)]
pub fn utf16_prefix(units: &[u16], count: Int) -> bool {
    pearlite! {
        within(units@.len(), 0, count)
        && (forall<i: Int> 0 <= i && i < count ==>
            (high_surrogate(units@[i]) ==> i + 1 < count && low_surrogate(units@[i + 1]))
             && (low_surrogate(units@[i]) ==> 0 < i && high_surrogate(units@[i - 1])))
    }
}

/// Logical equality with the thin permission pointer preserves provenance.
/// A numeric address comparison alone would be insufficient.
#[logic(open)]
pub fn readable_bytes(p: PCSTR, perm: &Perm<*const [u8]>, count: Int) -> bool {
    pearlite! {
        !p.0.is_null_logic() && p.0 == (*perm.ward()).thin()
        && within(perm.val_unsized()@.len(), 0, count)
    }
}

#[logic(open)]
pub fn readable_wide(p: PCWSTR, perm: &Perm<*const [u16]>, count: Int) -> bool {
    pearlite! {
        !p.0.is_null_logic() && p.0 == (*perm.ward()).thin()
        && within(perm.val_unsized()@.len(), 0, count)
    }
}

#[logic(open)]
pub fn readable_byte_z(p: PCSTR, perm: &Perm<*const [u8]>, end: Int) -> bool {
    pearlite! { readable_bytes(p, perm, end + 1) && byte_z_at(perm.val_unsized(), end) }
}

#[logic(open)]
pub fn readable_utf16_z(p: PCWSTR, perm: &Perm<*const [u16]>, end: Int) -> bool {
    pearlite! {
        readable_wide(p, perm, end + 1)
        && wide_z_at(perm.val_unsized(), end)
        && utf16_prefix(perm.val_unsized(), end)
    }
}

/// Matches a destination to an existing initialized slice. The caller must
/// retain an exclusive borrow of the permission throughout the write.
#[logic(open)]
pub fn wide_destination(p: PWSTR, perm: &mut Perm<*const [u16]>, capacity: Int) -> bool {
    pearlite! { readable_wide(PCWSTR(p.0 as *const u16), perm, capacity) }
}

/// A single send buffer backed by an initialized slice.
#[logic(open)]
pub fn send_buffer(b: &WSABUF, perm: &Perm<*const [u8]>) -> bool {
    pearlite! { readable_bytes(PCSTR(b.buf.0 as *const u8), perm, b.len@) }
}

/// The logical EOF of a regular file. A transfer within EOF can still fail.
#[logic(open)]
pub fn within_eof(info: &FILE_STANDARD_INFO, offset: Int, bytes: Int) -> bool {
    pearlite! { info.Directory@ == 0 && within(info.EndOfFile@, offset, bytes) }
}

/// Relate a successful set-EOF request to a fresh observation in the absence
/// of intervening changes. Allocation size is intentionally unconstrained.
#[logic(open)]
pub fn matching_eof(request: &FILE_END_OF_FILE_INFO, info: &FILE_STANDARD_INFO) -> bool {
    pearlite! {
        request.EndOfFile@ >= 0 && info.Directory@ == 0
        && info.EndOfFile@ == request.EndOfFile@
    }
}

/// Client-maintained history at a logical instant. The ledger is scoped
/// to an authority (e.g. a process), with monotonically fresh generations
/// for each reused identifier. A record is not a linear ownership token.
pub struct Slot<T> {
    pub authority: Int,
    pub raw: T,
    pub generation: Int,
    pub live: bool,
}

#[logic(open)]
pub fn same_instance<T>(a: Slot<T>, b: Slot<T>) -> bool {
    pearlite! {
        a.authority == b.authority && a.raw == b.raw
        && 0 <= a.generation && a.generation == b.generation
    }
}

/// A successful retirement invalidates this ledger entry only.
/// Duplicate handles referring to the same kernel object have separate slots.
#[logic(open)]
pub fn retire<T>(before: Slot<T>, after: Slot<T>) -> bool {
    pearlite! { same_instance(before, after) && before.live && !after.live }
}

/// A new acquisition of a previously retired raw value.
#[logic(open)]
pub fn reuse<T>(old: Slot<T>, fresh: Slot<T>) -> bool {
    pearlite! {
        old.authority == fresh.authority && old.raw == fresh.raw
        && 0 <= old.generation && old.generation < fresh.generation
        && !old.live && fresh.live
    }
}

/// A close followed by reuse of the same value cannot revive the old entry.
#[logic(open)]
#[requires(retire(old, dead_slot) && reuse(dead_slot, fresh))]
#[ensures(!same_instance(old, fresh))]
pub fn stale_after_reuse<T>(old: Slot<T>, dead_slot: Slot<T>, fresh: Slot<T>) {}

/// Use only for an externally established successful CloseHandle operation
/// on a client-owned kernel handle of a kind supporting that close API.
#[logic(open)]
pub fn kernel_close(before: Slot<HANDLE>, after: Slot<HANDLE>) -> bool {
    pearlite! { retire(before, after) }
}

/// Successful closesocket, which releases the socket value independently
/// of pending network completion notifications.
#[logic(open)]
pub fn socket_close(before: Slot<SOCKET>, after: Slot<SOCKET>) -> bool {
    pearlite! { retire(before, after) }
}

/// Local permission to attempt each operation on a connected stream.
/// The remote peer might have disconnected independently.
pub struct Directions {
    pub socket: Slot<SOCKET>,
    pub send: bool,
    pub receive: bool,
}

/// A successful SD_RECEIVE, SD_SEND or SD_BOTH update.
/// Shutdown never grants a new direction and leaves the socket open.
#[logic(open)]
pub fn shutdown_stream(before: Directions, how: WINSOCK_SHUTDOWN_HOW, after: Directions) -> bool {
    pearlite! {
        same_instance(before.socket, after.socket)
        && before.socket.live && after.socket.live
        && (how == SD_RECEIVE || how == SD_SEND || how == SD_BOTH)
        && after.send == (before.send && how == SD_RECEIVE)
        && after.receive == (before.receive && how == SD_SEND)
    }
}

#[logic(open)]
#[requires(shutdown_stream(before, how, after))]
#[ensures(after.send ==> before.send)]
#[ensures(after.receive ==> before.receive)]
pub fn shutdown_is_monotone(before: Directions, how: WINSOCK_SHUTDOWN_HOW, after: Directions) {}

/// Correlate a successful process creation with its two lifetime records.
/// The numeric process and thread IDs are separate from the owned handles.
#[logic(open)]
pub fn process_pair(
    info: &PROCESS_INFORMATION,
    process: Slot<HANDLE>,
    thread: Slot<HANDLE>,
) -> bool {
    pearlite! {
        process.live && thread.live && 0 <= process.generation && 0 <= thread.generation
        && process.authority == thread.authority
        && process.raw == info.hProcess && thread.raw == info.hThread
        && process.raw != thread.raw
    }
}

/// A single overlapped file operation on a caller-maintained timeline.
/// Each reuse of the OVERLAPPED storage needs its own generation.
pub struct Submission {
    pub owner: Slot<HANDLE>,
    pub operation: Slot<*mut OVERLAPPED>,
    pub requested: Int,
}

/// Match an existing exclusive OVERLAPPED permission before submission.
/// No access through this permission is allowed until completion.
#[logic(open)]
pub fn ready_to_submit(s: Submission, permission: &mut Perm<*const OVERLAPPED>) -> bool {
    pearlite! {
        s.owner.live && s.operation.live
        && s.owner.generation >= 0 && s.operation.generation >= 0
        && s.owner.authority == s.operation.authority
        && !s.operation.raw.is_null_logic()
        && s.operation.raw as *const OVERLAPPED == *permission.ward()
        && 0 <= s.requested && s.requested <= u32::MAX@
    }
}

/// A *successful*, matching, bounded transfer discharges one operation.
/// The IO completion entry does not contain a generation. The caller must
/// independently associate the packet with this submission before use.
#[logic(open)]
pub fn transfer_completed(
    s: Submission,
    completed: Slot<*mut OVERLAPPED>,
    packet: &OVERLAPPED_ENTRY,
) -> bool {
    pearlite! {
        s.owner.live && s.owner.generation >= 0
        && s.owner.authority == s.operation.authority
        && retire(s.operation, completed)
        && packet.lpOverlapped == s.operation.raw
        && !packet.lpOverlapped.is_null_logic()
        && within(s.requested, 0, packet.dwNumberOfBytesTransferred@)
        && s.requested <= u32::MAX@
    }
}

/// Local COM accounting for one interface in a client ledger. This is
/// independent of both the global reference count and object identity.
pub struct ComCredits {
    pub interface: Slot<IUnknown>,
    pub balance: Int,
}

#[logic(open)]
pub fn com_add_ref(before: ComCredits, after: ComCredits) -> bool {
    pearlite! {
        same_instance(before.interface, after.interface)
        && before.interface.live && after.interface.live
        && 0 < before.balance && after.balance == before.balance + 1
    }
}

#[logic(open)]
pub fn com_release(before: ComCredits, after: ComCredits) -> bool {
    pearlite! {
        same_instance(before.interface, after.interface)
        && before.interface.live && 0 < before.balance
        && after.balance == before.balance - 1
        && after.interface.live == (after.balance > 0)
    }
}

/// Releasing the last local reference prohibits another release in this
/// ledger until an acquisition introduces a new entry.
#[logic(open)]
#[requires(com_release(before, after) && before.balance == 1)]
#[ensures(!after.interface.live && after.balance == 0)]
pub fn no_local_credit_left(before: ComCredits, after: ComCredits) {}
