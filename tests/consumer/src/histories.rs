//! A client can compose verified observations without wrapping a Windows call.
//! Each requires clause is evidence supplied by the client for one history.
use creusot_std::prelude::*;
use windows::core::WIN32_ERROR;
use windows_creusot::models::{
    allocation::{LegacyBlock, legacy_lock, movable_unlock},
    resource::{
        overlapped::{Outcome, Request, cancel, completed, outstanding, same_request},
        reuse, same_instance,
    },
    synchronization::{Semaphore, semaphore_acquired, semaphore_release},
};

/// Reusing both addresses after a terminal observation cannot turn the new
/// submission into the one targeted by the original cancellation request.
#[logic]
#[requires(cancel(issued, issued.transfer.owner, issued.transfer.operation, pending))]
#[requires(completed(pending, status, outcome, done))]
#[requires(outstanding(next) && reuse(done.buffer, next.buffer))]
#[requires(reuse(done.transfer.operation, next.transfer.operation))]
#[ensures(pending.transfer.operation.live && pending.buffer.live && pending.cancellation_requested)]
#[ensures(!same_instance(issued.buffer, next.buffer) && !same_request(issued, next))]
pub fn cancel_then_reuse(
    issued: Request,
    pending: Request,
    status: WIN32_ERROR,
    outcome: Outcome,
    done: Request,
    next: Request,
) {
}

/// One lock remains after the first unlock. Only the second releases the base.
#[logic]
#[requires(start.movable && start.locks == 0)]
#[requires(legacy_lock(start, p, first) && legacy_lock(first, q, second))]
#[requires(movable_unlock(second, held, once) && movable_unlock(once, end, twice))]
#[ensures(p == q && held && once.address == Some(p))]
#[ensures(!end && twice.address == None && twice.locks == 0)]
pub fn nested_unlock<T>(
    start: LegacyBlock<T>,
    first: LegacyBlock<T>,
    second: LegacyBlock<T>,
    once: LegacyBlock<T>,
    twice: LegacyBlock<T>,
    p: *mut core::ffi::c_void,
    q: *mut core::ffi::c_void,
    held: bool,
    end: bool,
) {
}

/// In an isolated history a successful wait creates room for one release.
/// The returned previous count is the count after the wait.
#[logic]
#[requires(semaphore_acquired(start, held))]
#[requires(semaphore_release(held, 1i32, ok, previous, restored))]
#[ensures(ok && restored.count == start.count && restored.maximum == start.maximum)]
#[ensures(match previous { Some(n) => n@ + 1 == start.count, None => true })]
pub fn semaphore_round_trip(
    start: Semaphore,
    held: Semaphore,
    ok: bool,
    previous: Option<i32>,
    restored: Semaphore,
) {
}
