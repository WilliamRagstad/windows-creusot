//! Clipboard loans and message-based Winsock lookups.
//!
//! The client supplies a consistent per-process history, fresh generations,
//! the observed operations and real permissions. A relation cannot create a
//! permission, attest an OS event or enforce uniqueness of its own snapshots.

use super::{
    allocation::{LegacyBlock, legacy_state},
    resource::{Slot, readable_bytes, retire, same_instance},
};
use creusot_std::{ghost::Perm, prelude::*, std::ptr::PointerExt};
use windows::{
    Win32::Foundation::{HANDLE, HGLOBAL, HWND, WPARAM},
    core::PCSTR,
};

/// An ordinary OpenClipboard session with a non-null window. The slot tracks
/// the opening. Use a fresh generation for every open. Revision is a local
/// monotone counter independent of Windows' DWORD clipboard sequence number.
pub struct Clipboard {
    pub opening: Slot<HWND>,
    pub revision: Int,
    pub owner: bool,
    pub locks: Seq<Loan>,
}

/// An observation of a clipboard-controlled handle, never a freeable block.
pub struct Loan {
    pub opening: Slot<HWND>,
    pub revision: Int,
    pub format: u32,
    pub data: HANDLE,
}

#[logic(open)]
pub fn opened(c: Clipboard) -> bool {
    pearlite! {
        c.opening.live && !c.opening.raw.0.is_null_logic()
        && 0 <= c.opening.generation && 0 <= c.revision
        && (forall<i: Int> 0 <= i && i < c.locks.len() ==>
            c.locks[i].opening == c.opening && c.locks[i].revision == c.revision)
    }
}

/// Conservative invalidation on any content change, including a replacement
/// of the same format. Every outstanding client lock retains its own loan.
#[logic(open)]
pub fn current(c: Clipboard, loan: Loan) -> bool {
    pearlite! {
        opened(c) && loan.opening == c.opening && loan.revision == c.revision
        && !loan.data.0.is_null_logic() && loan.data.0.addr_logic() != usize::MAX
    }
}

/// Correlate an observed successful GetClipboardData with its opening.
#[logic(open)]
pub fn borrowed(c: Clipboard, format: u32, returned: HANDLE, loan: Loan) -> bool {
    pearlite! {
        current(c, loan) && loan.format == format && loan.data == returned
    }
}

/// One observed GlobalLock or matching GlobalUnlock on a current memory
/// format. Remove exactly one credit for this handle, format and revision.
#[logic(open)]
pub fn clipboard_lock(c: Clipboard, loan: Loan, acquire: bool, next: Clipboard) -> bool {
    pearlite! {
        current(c, loan) && current(next, loan) && next.owner == c.owner
        && (if acquire {
            next.locks.len() == c.locks.len() + 1
            && next.locks == c.locks.concat(Seq::singleton(loan))
        } else {
            next.locks.len() + 1 == c.locks.len()
            && (exists<i: Int> 0 <= i && i < c.locks.len()
                && c.locks[i] == loan && next.locks == c.locks.removed(i))
        })
    }
}

/// Revision change shared by EmptyClipboard and immediate publication.
/// Emptying establishes ownership for the non-null opening window.
#[logic(open)]
pub fn changed(c: Clipboard, next: Clipboard) -> bool {
    pearlite! {
        opened(c) && c.locks.len() == 0 && next.locks.len() == 0 && next.owner
        && next.opening == c.opening && next.revision == c.revision + 1
    }
}

/// Successful immediate SetClipboardData with ordinary movable HGLOBAL data.
/// Require no outstanding locks and retire the *client ownership* entry.
/// The system may keep the allocation alive. Exclude delayed rendering,
/// private formats and WM_RENDERFORMAT / WM_RENDERALLFORMATS callbacks.
#[logic(open)]
pub fn published(
    c: Clipboard,
    format: u32,
    supplied: HANDLE,
    block: LegacyBlock<HGLOBAL>,
    relinquished: Slot<HGLOBAL>,
    returned: HANDLE,
    next: Clipboard,
    loan: Loan,
) -> bool {
    pearlite! {
        c.owner && changed(c, next)
        && legacy_state(block) && block.movable && !block.discarded
        && block.locks == 0 && block.capacity > 0
        && block.handle.authority == c.opening.authority
        && !supplied.0.is_null_logic() && supplied.0.addr_logic() != usize::MAX
        && supplied.0 == block.handle.raw.0 && retire(block.handle, relinquished)
        && borrowed(next, format, returned, loan)
    }
}

/// An observed CloseClipboard invalidates every loan from this opening.
#[logic(open)]
pub fn closed(c: Clipboard, next: Clipboard) -> bool {
    pearlite! {
        opened(c) && c.locks.len() == 0 && retire(c.opening, next.opening)
        && next.locks.len() == 0 && next.revision == c.revision && next.owner == c.owner
    }
}

#[logic(open)]
#[requires(current(c, loan))]
#[requires(changed(c, next) || closed(c, next))]
#[ensures(!current(next, loan))]
pub fn clipboard_mutation_revokes(c: Clipboard, next: Clipboard, loan: Loan) {}

#[logic(open)]
#[requires(clipboard_lock(c, loan, true, next))]
#[ensures(!closed(next, later) && !changed(next, later))]
pub fn clipboard_lock_blocks_close(c: Clipboard, loan: Loan, next: Clipboard, later: Clipboard) {}

/// WSAAsyncGet* task identity and one exclusive reservation of the output
/// buffer. The task identifier cannot be released with CloseHandle.
pub struct Lookup {
    pub task: Slot<HANDLE>,
    pub window: Slot<HWND>,
    pub message: u32,
    pub buffer: Slot<*const u8>,
    pub capacity: Int,
}

#[logic(open)]
pub fn pending(r: Lookup) -> bool {
    pearlite! {
        r.task.live && r.window.live && r.buffer.live
        && 0 <= r.task.generation && 0 <= r.window.generation && 0 <= r.buffer.generation
        && r.task.authority == r.window.authority && r.task.authority == r.buffer.authority
        && !r.task.raw.0.is_null_logic() && r.task.raw.0.addr_logic() != usize::MAX
        && !r.window.raw.0.is_null_logic() && !r.buffer.raw.is_null_logic()
        && 0 < r.capacity && r.capacity <= i32::MAX@
    }
}

/// At accepted submission reserve the exact output slice until termination.
/// Input strings, provider startup and a live receiving window are additional
/// caller obligations.
#[logic(open)]
pub fn submitted(
    r: Lookup,
    window: HWND,
    message: u32,
    returned: HANDLE,
    data: &mut Perm<*const [u8]>,
) -> bool {
    pearlite! {
        pending(r) && r.task.raw == returned && r.window.raw == window && r.message == message
        && readable_bytes(PCSTR(r.buffer.raw), data, r.capacity)
        && r.capacity == data.val_unsized()@.len()
    }
}

#[logic(open)]
pub fn settled(r: Lookup, next: Lookup) -> bool {
    pearlite! {
        pending(r) && retire(r.task, next.task) && retire(r.buffer, next.buffer)
        && next.window == r.window && next.message == r.message && next.capacity == r.capacity
    }
}

/// Pass the low 32 bits of the observed LPARAM. The high word is the
/// Winsock error, the low word is the data size or a required size on
/// WSAENOBUFS. Require independent attribution to this task generation.
#[logic(open)]
pub fn replied(
    r: Lookup,
    window: Slot<HWND>,
    message: u32,
    task: Slot<HANDLE>,
    wparam: WPARAM,
    packed: u32,
    error: u16,
    size: u16,
    next: Lookup,
) -> bool {
    pearlite! {
        settled(r, next) && window == r.window && message == r.message && task == r.task
        && wparam.0 == task.raw.0.addr_logic()
        && packed@ == 65536 * error@ + size@
        && (error@ == 0 ==> size@ <= r.capacity)
    }
}

/// WSACancelAsyncRequest on this exact task. Failure can race with a queued
/// reply, so keep both reservations pending until terminal evidence arrives.
#[logic(open)]
pub fn cancel_lookup(r: Lookup, task: Slot<HANDLE>, success: bool, next: Lookup) -> bool {
    pearlite! {
        pending(r) && task == r.task
        && (if success { settled(r, next) } else { next == r })
    }
}

#[logic(open)]
#[requires(cancel_lookup(r, task, false, next))]
#[ensures(pending(next) && next.buffer == r.buffer && next.task == r.task)]
pub fn failed_cancellation_keeps_buffer(r: Lookup, task: Slot<HANDLE>, next: Lookup) {}

#[logic(open)]
#[requires(settled(r, next))]
#[ensures(!pending(next) && !settled(next, later))]
#[ensures(same_instance(r.buffer, next.buffer) && !next.buffer.live && !next.task.live)]
pub fn lookup_settles_once(r: Lookup, next: Lookup, later: Lookup) {}
