//! Ledger for a single overlapped ReadFile / WriteFile on a present slice.
//! Operation and data reservations retire together on observed completion.
use super::{
    Slot, Submission, readable_bytes, ready_to_submit, retire, same_instance, transfer_completed,
    within,
};
use creusot_std::{ghost::Perm, prelude::*, std::ptr::PointerExt};
use windows::{
    Win32::{
        Foundation::{
            ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, ERROR_OPERATION_ABORTED, ERROR_SUCCESS, HANDLE,
            WIN32_ERROR,
        },
        System::IO::{OVERLAPPED, OVERLAPPED_ENTRY},
    },
    core::PCSTR,
};

pub enum Direction {
    Read,
    Write,
}

/// The owner is a snapshot at issue time. The buffer slot describes a
/// reservation, not the lifetime of the underlying allocation.
pub struct Request {
    pub transfer: Submission,
    pub buffer: Slot<*const u8>,
    pub direction: Direction,
    pub cancellation_requested: bool,
}

/// The client still owes a terminal observation. Windows might have finished.
#[logic(open)]
pub fn outstanding(r: Request) -> bool {
    pearlite! {
        r.transfer.owner.live && r.transfer.operation.live && r.buffer.live
        && r.transfer.owner.authority == r.transfer.operation.authority
        && r.transfer.owner.authority == r.buffer.authority
        && 0 <= r.transfer.owner.generation && 0 <= r.transfer.operation.generation
        && 0 <= r.buffer.generation && !r.transfer.operation.raw.is_null_logic()
        && !r.buffer.raw.is_null_logic() && within(u32::MAX@, 0, r.transfer.requested)
    }
}

/// At issue, reserve the exact projected slice and the distinct OVERLAPPED.
/// Keep both exclusive permissions inaccessible until the request is settled.
#[logic(open)]
pub fn reserve(
    r: Request,
    control: &mut Perm<*const OVERLAPPED>,
    data: &mut Perm<*const [u8]>,
) -> bool {
    pearlite! {
        outstanding(r) && !r.cancellation_requested
        && ready_to_submit(r.transfer, control)
        && readable_bytes(PCSTR(r.buffer.raw), data, r.transfer.requested)
        && r.transfer.requested == data.val_unsized()@.len()
    }
}

#[logic(open)]
pub fn same_request(a: Request, b: Request) -> bool {
    pearlite! {
        a.direction == b.direction && a.transfer.owner == b.transfer.owner
        && a.transfer.requested == b.transfer.requested
        && same_instance(a.transfer.operation, b.transfer.operation)
        && same_instance(a.buffer, b.buffer)
    }
}

/// Successful cancellation request directed at one matching OVERLAPPED.
/// Never use the success of CancelIoEx as evidence of completion.
#[logic(open)]
pub fn cancel(
    before: Request,
    file: Slot<HANDLE>,
    operation: Slot<*mut OVERLAPPED>,
    after: Request,
) -> bool {
    pearlite! {
        outstanding(before) && file == before.transfer.owner
        && operation == before.transfer.operation && same_request(before, after)
        && after.cancellation_requested && after.buffer.live && after.transfer.operation.live
    }
}

/// Use only with a separately confirmed terminal observation for this
/// generation. A failed poll, stale last-error value or timeout is insufficient.
/// A failed transfer can still have changed data.
pub enum Outcome {
    Transferred(u32),
    Aborted,
    Failed(WIN32_ERROR),
}

/// Normalized Win32 code, with ERROR_SUCCESS denoting the success path.
/// This is not a raw NTSTATUS from OVERLAPPED_ENTRY.Internal.
#[logic(open)]
pub fn completed(before: Request, status: WIN32_ERROR, outcome: Outcome, after: Request) -> bool {
    pearlite! {
        outstanding(before) && same_request(before, after)
        && retire(before.transfer.operation, after.transfer.operation)
        && retire(before.buffer, after.buffer)
        && before.cancellation_requested == after.cancellation_requested
        && match outcome {
            Outcome::Transferred(n) =>
                status == ERROR_SUCCESS && within(before.transfer.requested, 0, n@),
            Outcome::Aborted => status == ERROR_OPERATION_ABORTED,
            Outcome::Failed(code) =>
                code == status && code != ERROR_SUCCESS && code != ERROR_OPERATION_ABORTED
                && code != ERROR_IO_PENDING && code != ERROR_IO_INCOMPLETE,
        }
    }
}

/// Successful completion packet from the expected port, independently
/// attributed to this generation. A matching address and key are insufficient.
#[logic(open)]
pub fn successful_packet(
    before: Request,
    key: usize,
    packet: &OVERLAPPED_ENTRY,
    after: Request,
) -> bool {
    pearlite! {
        packet.lpCompletionKey == key
        && transfer_completed(before.transfer, after.transfer.operation, packet)
        && completed(before, ERROR_SUCCESS, Outcome::Transferred(packet.dwNumberOfBytesTransferred), after)
    }
}

#[logic(open)]
#[requires(cancel(before, file, operation, after))]
#[ensures(outstanding(after))]
#[ensures(before.transfer.operation == after.transfer.operation && before.buffer == after.buffer)]
pub fn cancel_holds_both_reservations(
    before: Request,
    file: Slot<HANDLE>,
    operation: Slot<*mut OVERLAPPED>,
    after: Request,
) {
}

#[logic(open)]
#[requires(completed(before, status, outcome, after))]
#[ensures(!after.buffer.live && !after.transfer.operation.live)]
#[ensures(!completed(after, another_status, another_outcome, next))]
pub fn completed_once(
    before: Request,
    status: WIN32_ERROR,
    outcome: Outcome,
    after: Request,
    another_status: WIN32_ERROR,
    another_outcome: Outcome,
    next: Request,
) {
}

/// When the transfer wins a race against cancellation, its count is still
/// bounded by the original request, even after the cancel step.
#[logic(open)]
#[requires(cancel(before, before.transfer.owner, before.transfer.operation, pending))]
#[requires(successful_packet(pending, key, packet, after))]
#[ensures(packet.dwNumberOfBytesTransferred@ <= before.transfer.requested)]
#[ensures(retire(before.buffer, after.buffer))]
pub fn packet_within_request(
    before: Request,
    pending: Request,
    key: usize,
    packet: &OVERLAPPED_ENTRY,
    after: Request,
) {
}
