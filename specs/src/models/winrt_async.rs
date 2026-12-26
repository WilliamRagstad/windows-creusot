//! A client protocol for one serialized WinRT asynchronous operation.
//! These are relations on evidence, never contracts on arbitrary COM servers.
//! See docs/winrt-async.md for the aliasing and linearization assumptions.
use crate::winrt_error::code;
use creusot_std::prelude::*;
use windows::{
    Foundation::{AsyncStatus, IAsyncInfo},
    core::{HRESULT, Result as WinResult},
};

/// A fresh logical instance distinguishes objects even when Id() is reused.
/// The client establishes that the IAsyncInfo reference belongs to this object.
pub struct Binding {
    pub reference: IAsyncInfo,
    pub instance: Int,
}

/// The value is an immutable observation, e.g. a byte count and stream revision.
/// Use () for an action. Do not copy mutable contents through an interface pointer.
pub enum Phase<T> {
    Running,
    Succeeded(T),
    Canceled,
    Failed(HRESULT),
}

pub struct State<T> {
    pub instance: Int,
    pub id: u32,
    pub with_progress: bool,
    pub reports: Int,
    pub phase: Phase<T>,
    pub requested: bool,
    pub handler: Option<Int>,
    pub notified: bool,
    pub taken: bool,
    pub closed: bool,
}

/// The operation returned by an initiating call and its initial observation.
pub struct Launch<I, T> {
    pub operation: I,
    pub info: Binding,
    pub state: State<T>,
}

#[logic(open)]
pub fn status<T>(s: State<T>) -> AsyncStatus {
    pearlite! {
        match s.phase {
            Phase::Running => AsyncStatus::Started,
            Phase::Succeeded(_) => AsyncStatus::Completed,
            Phase::Canceled => AsyncStatus::Canceled,
            Phase::Failed(_) => AsyncStatus::Error,
        }
    }
}

#[logic(open)]
pub fn terminal<T>(s: State<T>) -> bool {
    pearlite! { status(s) != AsyncStatus::Started }
}

#[logic(open)]
pub fn valid<T>(s: State<T>) -> bool {
    pearlite! {
        s.instance >= 0 && s.reports >= 0 && (s.with_progress || s.reports == 0)
        && match s.handler {
            Some(token) => token >= 0 && (!s.closed || s.notified),
            None => !s.notified,
        }
        && (!s.notified || terminal(s))
        && (!s.closed || terminal(s))
        && (!s.taken || status(s) == AsyncStatus::Completed)
        && match s.phase { Phase::Failed(hr) => hr.0@ < 0, _ => true }
    }
}

/// A returned operation may already be terminal. Starting the call and
/// settling the operation have different failure channels.
#[logic(open)]
pub fn initial<T>(s: State<T>) -> bool {
    pearlite! {
        valid(s) && !s.closed && !s.requested && !s.notified && !s.taken
        && s.reports == 0 && s.handler == None
    }
}

#[logic(open)]
pub fn launched<I, T>(call: WinResult<I>, next: Option<Launch<I, T>>) -> bool {
    pearlite! {
        match (call, next) {
            (Err(_), None) => true,
            (Ok(op), Some(x)) => op == x.operation && x.info.instance == x.state.instance
                && initial(x.state),
            _ => false,
        }
    }
}

/// Each getter result is a separate observation. Two calls are not atomic.
#[logic(open)]
pub fn status_read<T>(info: Binding, s: State<T>, observed: WinResult<AsyncStatus>) -> bool {
    pearlite! {
        valid(s) && !s.closed && info.instance == s.instance
        && match observed { Ok(v) => v == status(s), Err(e) => code(e).0@ < 0 }
    }
}

#[logic(open)]
pub fn id_read<T>(info: Binding, s: State<T>, observed: WinResult<u32>) -> bool {
    pearlite! {
        valid(s) && !s.closed && info.instance == s.instance
        && match observed { Ok(v) => v == s.id, Err(e) => code(e).0@ < 0 }
    }
}

/// ErrorCode is queried here only on the Error branch. A failed getter
/// carries its own HRESULT, which need not be the failure of the operation.
#[logic(open)]
pub fn error_read<T>(info: Binding, s: State<T>, observed: WinResult<HRESULT>) -> bool {
    pearlite! {
        valid(s) && !s.closed && info.instance == s.instance
        && match s.phase {
            Phase::Failed(hr) => match observed {
                Ok(v) => v == hr,
                Err(e) => code(e).0@ < 0,
            },
            _ => false,
        }
    }
}

/// Capabilities and observations in one history. Register is the successful
/// assignment point, which may precede a synchronous callback inside the setter.
pub enum Event<T> {
    RequestCancel,
    Progress,
    Settle(Phase<T>),
    Register(Int),
    Notify(Int, AsyncStatus),
    Take(T),
    Status(AsyncStatus),
    ErrorCode(HRESULT),
    Id(u32),
    Close,
}

/// Only successful transitions are recorded. An unknown side effect after
/// a failing call requires fresh evidence before continuing the history.
#[logic(open)]
pub fn step<T>(before: State<T>, event: Event<T>, after: State<T>) -> bool {
    pearlite! {
        valid(before) && !before.closed && valid(after)
        && before.instance == after.instance && before.id == after.id
        && before.with_progress == after.with_progress
        && match event {
            Event::RequestCancel => !terminal(before),
            Event::Progress => before.with_progress && !terminal(before),
            Event::Settle(_) => !terminal(before) && terminal(after),
            Event::Register(token) => before.handler == None && token >= 0,
            Event::Notify(token, observed) => before.handler == Some(token)
                && !before.notified && terminal(before) && observed == status(before),
            Event::Take(value) => !before.taken && before.phase == Phase::Succeeded(value),
            Event::Status(observed) => observed == status(before),
            Event::ErrorCode(hr) => before.phase == Phase::Failed(hr),
            Event::Id(id) => id == before.id,
            Event::Close => terminal(before) && (before.handler == None || before.notified),
        }
        && after.requested == (before.requested || event == Event::RequestCancel)
        && after.closed == (event == Event::Close)
        && after.phase == match event { Event::Settle(p) => p, _ => before.phase }
        && after.handler == match event { Event::Register(h) => Some(h), _ => before.handler }
        && after.notified == match event { Event::Notify(_, _) => true, _ => before.notified }
        && after.taken == match event { Event::Take(_) => true, _ => before.taken }
        && after.reports == before.reports + (if event == Event::Progress { 1 } else { 0 })
    }
}

/// Successful GetResults consumes the modeled result. This discipline is
/// safe for one-shot producers even when another provider allows more reads.
#[logic(open)]
pub fn retrieved<T>(info: Binding, before: State<T>, value: T, after: State<T>) -> bool {
    pearlite! {
        info.instance == before.instance && step(before, Event::Take(value), after)
    }
}

/// One snapshot at launch and one after each event. No event from a stale
/// alias can be spliced in by reusing the numeric WinRT Id.
#[logic(open)]
pub fn history<T>(states: Seq<State<T>>, events: Seq<(Binding, Event<T>)>) -> bool {
    pearlite! {
        states.len() == events.len() + 1 && initial(states[0])
        && (forall<i: Int> 0 <= i && i < events.len() ==>
            events[i].0.instance == states[i].instance &&
            step(states[i], events[i].1, states[i + 1]))
    }
}

#[logic]
#[requires(step(before, event, after) && terminal(before))]
#[ensures(before.phase == after.phase)]
pub fn outcome_stable<T>(before: State<T>, event: Event<T>, after: State<T>) {}

#[logic]
#[requires(step(before, Event::Close, closed))]
#[ensures(!step(closed, event, next))]
pub fn close_revokes_aliases<T>(
    before: State<T>,
    closed: State<T>,
    event: Event<T>,
    next: State<T>,
) {
}
