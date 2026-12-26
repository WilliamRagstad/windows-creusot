//! Optional linear history for windows-core Free. The client supplies one
//! authentic, exclusive release right for a particular resource incarnation.
//! Resource identity and generation come from the client, never from raw bits.
//! An API-specific history must separately establish that release is legal.
use creusot_std::prelude::*;

pub struct Ticket<H> {
    pub wrapper: H,
    pub identity: Int,
    pub generation: Int,
    pub outstanding: Int,
    pub phase: Phase,
}

pub enum Phase {
    Owned,
    Borrowed,
    Attempted,
    Released,
}

#[logic(open)]
pub fn same<H>(a: Ticket<H>, b: Ticket<H>) -> bool {
    pearlite! {
        a.identity == b.identity && a.generation == b.generation
        && a.wrapper == b.wrapper
    }
}

/// A copied wrapper has no independent authority. Outstanding uses include
/// operations that can still complete after a cancellation request.
#[logic(open)]
pub fn allowed<H>(ticket: Ticket<H>) -> bool {
    pearlite! {
        ticket.identity >= 0 && ticket.generation >= 0
        && ticket.phase == Phase::Owned && ticket.outstanding == 0
    }
}

/// Consume the right when the closer actually runs. Its status was discarded.
/// This describes a protocol for the caller, independent of OS success.
#[logic(open)]
pub fn attempt<H>(before: Ticket<H>, after: Ticket<H>) -> bool {
    pearlite! {
        allowed(before) && same(before, after)
        && after.outstanding == 0 && after.phase == Phase::Attempted
    }
}

/// A separate observation of successful release is required. There is no
/// generic edge from Attempted to Owned, even when the bits are unchanged.
#[logic(open)]
pub fn confirm<H>(before: Ticket<H>, observed_release: bool, after: Ticket<H>) -> bool {
    pearlite! {
        before.phase == Phase::Attempted && before.outstanding == 0
        && observed_release && same(before, after)
        && after.phase == Phase::Released && after.outstanding == 0
    }
}

#[logic(open)]
#[requires(attempt(before, after))]
#[ensures(!allowed(after))]
#[ensures(!attempt(after, later))]
pub fn no_second_attempt<H>(before: Ticket<H>, after: Ticket<H>, later: Ticket<H>) {}

#[logic(open)]
#[requires(before.phase == Phase::Borrowed || before.outstanding != 0)]
#[ensures(!attempt(before, after))]
pub fn blocked_while_in_use<H>(before: Ticket<H>, after: Ticket<H>) {}

#[logic(open)]
#[requires(confirm(before, success, after))]
#[ensures(success && !allowed(after))]
pub fn no_inferred_success<H>(before: Ticket<H>, success: bool, after: Ticket<H>) {}
