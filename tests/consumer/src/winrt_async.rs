//! Consequences in the client. No extern_spec is installed for custom async providers.
use creusot_std::prelude::*;
use windows::{Foundation::AsyncStatus, core::HRESULT};
use windows_creusot::models::winrt_async::{
    Binding, Event, Phase, State, error_read, history, initial, retrieved, status, step,
};

/// An explicit witness that cancellation can lose a race to successful completion.
#[logic]
#[requires(s.phase == Phase::Running && initial(s))]
#[ensures(step(s, Event::RequestCancel, result.0))]
#[ensures(status(result.0) == AsyncStatus::Started && result.0.requested)]
#[ensures(step(result.0, Event::Settle(Phase::Succeeded(value)), result.1))]
#[ensures(result.1.requested && status(result.1) == AsyncStatus::Completed)]
pub fn cancel_can_lose<T>(s: State<T>, value: T) -> (State<T>, State<T>) {
    pearlite! {
        let pending = State {
            instance: s.instance, id: s.id, with_progress: s.with_progress, reports: s.reports,
            phase: Phase::Running, requested: true, handler: None, notified: false,
            taken: false, closed: false,
        };
        let done = State {
            instance: s.instance, id: s.id, with_progress: s.with_progress, reports: s.reports,
            phase: Phase::Succeeded(value), requested: true, handler: None, notified: false,
            taken: false, closed: false,
        };
        (pending, done)
    }
}

#[logic]
#[requires(retrieved(a, before, x, after))]
#[ensures(after.taken && !retrieved(b, after, y, next))]
pub fn single_delivery<T>(
    a: Binding,
    b: Binding,
    before: State<T>,
    after: State<T>,
    next: State<T>,
    x: T,
    y: T,
) {
}

#[logic]
#[requires(step(s, Event::Register(token), assigned))]
#[requires(step(assigned, Event::Notify(token, observed), called))]
#[ensures(observed == status(s) && called.notified)]
#[ensures(!step(called, Event::Register(other), next))]
#[ensures(!step(called, Event::Notify(token, observed), next))]
pub fn callback_once<T>(
    s: State<T>,
    assigned: State<T>,
    called: State<T>,
    next: State<T>,
    token: Int,
    other: Int,
    observed: AsyncStatus,
) {
}

#[logic]
#[requires(error_read(info, s, Ok(error)))]
#[ensures(error.0@ < 0 && status(s) == AsyncStatus::Error)]
#[ensures(!retrieved(info, s, result_value, next))]
pub fn failed_operation<T>(
    info: Binding,
    s: State<T>,
    error: HRESULT,
    result_value: T,
    next: State<T>,
) {
}

#[logic]
#[requires(history(states, events) && 0 <= i && i < events.len())]
#[ensures(states[i].id == states[i + 1].id)]
#[ensures(states[i + 1].instance == events[i].0.instance)]
#[ensures(!states[i].closed)]
pub fn history_preserves_identity<T>(
    states: Seq<State<T>>,
    events: Seq<(Binding, Event<T>)>,
    i: Int,
) {
}
