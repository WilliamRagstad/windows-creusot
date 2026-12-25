//! Interface pointer credits under one canonical IUnknown identity.
//! Each account is scoped to the client's COM context and a single lifetime.
use super::{ComCredits, Slot, com_add_ref, com_release, same_instance};
use creusot_std::prelude::*;
use windows::Win32::Foundation::{S_FALSE, S_OK};
use windows::core::IUnknown;

/// The canonical pointer comes from a successful IID_IUnknown query.
/// The account may instead hold an erased, noncanonical interface pointer.
pub struct Reference {
    pub identity: Slot<IUnknown>,
    pub account: ComCredits,
}

#[logic(open)]
pub fn held(r: Reference) -> bool {
    pearlite! {
        r.identity.live && 0 <= r.identity.generation
        && r.account.interface.live && 0 <= r.account.interface.generation
        && r.identity.authority == r.account.interface.authority
        && 0 < r.account.balance
    }
}

/// A successful QueryInterface adds one local credit to the returned pointer.
/// Pass None only on first acquisition in the current lifetime. If the
/// pointer equals the source, it already has a live account.
#[logic(open)]
pub fn query(source: Reference, prior: Option<ComCredits>, acquired: Reference) -> bool {
    pearlite! {
        held(source) && held(acquired) && same_instance(source.identity, acquired.identity)
        && (source.account.interface.raw == acquired.account.interface.raw ==>
            prior == Some(source.account))
        && match prior {
            None => acquired.account.balance == 1,
            Some(previous) => com_add_ref(previous, acquired.account),
        }
    }
}

/// IID_IUnknown specifically requires the canonical pointer. Other successful
/// queries may return different addresses even for a repeated IID.
#[logic(open)]
pub fn query_unknown(source: Reference, prior: Option<ComCredits>, acquired: Reference) -> bool {
    pearlite! {
        query(source, prior, acquired)
        && acquired.account.interface.raw == source.identity.raw
    }
}

#[logic(open)]
#[requires(same_instance(a.identity, b.identity))]
#[requires(query_unknown(a, old_a, result_a) && query_unknown(b, old_b, result_b))]
#[ensures(result_a.account.interface.raw == result_b.account.interface.raw)]
pub fn queries_agree_on_identity(
    a: Reference,
    old_a: Option<ComCredits>,
    result_a: Reference,
    b: Reference,
    old_b: Option<ComCredits>,
    result_b: Reference,
) {
}

#[logic(open)]
#[requires(query(source, prior, acquired))]
#[requires(source.account.interface.raw == acquired.account.interface.raw)]
#[requires(com_release(acquired.account, after))]
#[ensures(after.interface.live && same_instance(source.account.interface, after.interface))]
#[ensures(after.balance == source.account.balance)]
pub fn query_of_same_pointer_balances(
    source: Reference,
    prior: Option<ComCredits>,
    acquired: Reference,
    after: ComCredits,
) {
}

/// Balance of explicit CoInitialize[Ex] calls on one thread lifetime.
/// No implicit MTA, neutral transitions, initialization spies or reentrancy.
pub struct Apartment {
    pub thread: Int,
    pub sta: Option<bool>,
    pub depth: Int,
}

#[logic(open)]
pub fn valid_apartment(a: Apartment) -> bool {
    pearlite! {
        a.thread >= 0 && a.depth >= 0 && (a.sta == None) == (a.depth == 0)
    }
}

/// A normal return in a complete, isolated history. Non-mode-related
/// failures remain possible and never create a cleanup obligation.
#[logic(open)]
pub fn initialize(
    before: Apartment,
    request_sta: bool,
    status: windows::core::HRESULT,
    after: Apartment,
) -> bool {
    pearlite! {
        valid_apartment(before) && valid_apartment(after) && after.thread == before.thread
        && (if status.0@ < 0 {
            after == before
        } else {
            after.sta == Some(request_sta) && after.depth == before.depth + 1
            && ((before.depth == 0 && status == S_OK)
                || (before.sta == Some(request_sta) && status == S_FALSE))
        })
    }
}

/// One completed CoUninitialize, on the same thread, without reentry.
#[logic(open)]
pub fn uninitialize(before: Apartment, after: Apartment) -> bool {
    pearlite! {
        valid_apartment(before) && valid_apartment(after)
        && before.thread == after.thread && after.depth + 1 == before.depth
        && (after.depth > 0 ==> after.sta == before.sta)
    }
}

#[logic(open)]
#[requires(initialize(a, sta, windows::Win32::Foundation::S_FALSE, b))]
#[requires(uninitialize(b, c))]
#[ensures(a.depth > 0 && a.sta == Some(sta))]
#[ensures(c.depth == a.depth && c.thread == a.thread && c.sta == a.sta)]
pub fn repeated_init_balances(a: Apartment, sta: bool, b: Apartment, c: Apartment) {}

#[logic(open)]
#[requires(initialize(a, sta, hr, b) && a.sta == Some(!sta))]
#[ensures(hr.0@ < 0 && b == a)]
pub fn incompatible_apartment(a: Apartment, sta: bool, hr: windows::core::HRESULT, b: Apartment) {}
