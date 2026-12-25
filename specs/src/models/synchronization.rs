//! Single-decision snapshots of events, semaphores and mutexes.
//! The caller supplies live object identities, rights and a stable observation
//! or a serialized history. Snapshots confer no ownership or progress.
use super::resource::handles::{Entry, open_entry, same_key};
use creusot_std::prelude::*;
use windows::Win32::{
    Foundation::{HANDLE, WAIT_ABANDONED_0, WAIT_EVENT, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{SystemServices::MAXIMUM_WAIT_OBJECTS, Threading::INFINITE},
};

pub struct Event {
    pub manual: bool,
    pub signaled: bool,
}

/// SetEvent or ResetEvent at its own update, before any competing waits.
#[logic(open)]
pub fn set_signal(before: Event, signal: bool, after: Event) -> bool {
    pearlite! { after.manual == before.manual && after.signaled == signal }
}

#[logic(open)]
pub fn event_acquired(before: Event, after: Event) -> bool {
    pearlite! { before.signaled && set_signal(before, before.manual, after) }
}

pub struct Semaphore {
    pub count: Int,
    pub maximum: Int,
}

#[logic(open)]
pub fn bounded(s: Semaphore) -> bool {
    pearlite! { 0 < s.maximum && s.maximum <= i32::MAX@ && 0 <= s.count && s.count <= s.maximum }
}

/// An authorized release with positive count, excluding unrelated failures.
/// previous is an observation only when the caller supplied a destination
/// and the call succeeded. Failure carries no evidence of a write.
#[logic(open)]
pub fn semaphore_release(
    before: Semaphore,
    amount: i32,
    succeeded: bool,
    previous: Option<i32>,
    after: Semaphore,
) -> bool {
    pearlite! {
        bounded(before) && 0 < amount@
        && succeeded == (before.count + amount@ <= before.maximum)
        && (if succeeded {
            after.maximum == before.maximum && after.count == before.count + amount@
            && match previous { Some(n) => n@ == before.count, None => true }
        } else {
            after == before && previous == None
        })
    }
}

#[logic(open)]
pub fn semaphore_acquired(before: Semaphore, after: Semaphore) -> bool {
    pearlite! {
        bounded(before) && 0 < before.count && after.maximum == before.maximum
        && after.count == before.count - 1
    }
}

/// Thread identities include the lifetime of the thread, even across ID reuse.
pub struct Mutex {
    pub owner: Option<Int>,
    pub depth: Int,
    pub abandoned: bool,
}

#[logic(open)]
pub fn valid_mutex(m: Mutex) -> bool {
    pearlite! {
        match m.owner {
            None => m.depth == 0,
            Some(t) => 0 <= t && 0 < m.depth && !m.abandoned,
        }
    }
}

/// The owner terminated without completely releasing the mutex.
#[logic(open)]
pub fn abandon(before: Mutex, thread: Int, after: Mutex) -> bool {
    pearlite! {
        valid_mutex(before) && before.owner == Some(thread)
        && after.owner == None && after.depth == 0 && after.abandoned
    }
}

/// A successful acquisition. The caller must handle abandoned data separately.
#[logic(open)]
pub fn mutex_acquired(before: Mutex, thread: Int, after: Mutex) -> bool {
    pearlite! {
        valid_mutex(before) && 0 <= thread
        && (before.owner == None || before.owner == Some(thread))
        && after.owner == Some(thread) && after.depth == before.depth + 1
        && !after.abandoned
    }
}

/// Ordinary ReleaseMutex on a valid object, including non-owner rejection.
#[logic(open)]
pub fn mutex_release(before: Mutex, thread: Int, succeeded: bool, after: Mutex) -> bool {
    pearlite! {
        valid_mutex(before) && 0 <= thread && succeeded == (before.owner == Some(thread))
        && (if succeeded {
            after.depth == before.depth - 1 && !after.abandoned
            && after.owner == (if after.depth == 0 { None } else { Some(thread) })
        } else {
            after == before
        })
    }
}

pub enum State {
    Event(Event),
    Semaphore(Semaphore),
    Mutex(Mutex),
}

pub struct Snapshot {
    pub handle: Entry,
    pub state: State,
}

#[logic(open)]
pub fn valid_state(s: State) -> bool {
    pearlite! {
        match s {
            State::Event(_) => true,
            State::Semaphore(sem) => bounded(sem),
            State::Mutex(m) => valid_mutex(m),
        }
    }
}

/// The current owner can acquire its own mutex even when it is nonsignaled.
#[logic(open)]
pub fn ready(s: State, thread: Int) -> bool {
    pearlite! {
        match s {
            State::Event(e) => e.signaled,
            State::Semaphore(sem) => sem.count > 0,
            State::Mutex(m) => m.owner == None || m.owner == Some(thread),
        }
    }
}

#[logic(open)]
pub fn abandoned(s: State) -> bool {
    pearlite! { match s { State::Mutex(m) => m.abandoned, _ => false } }
}

#[logic(open)]
pub fn acquired(before: Snapshot, thread: Int, after: Snapshot) -> bool {
    pearlite! {
        before.handle == after.handle
        && match (before.state, after.state) {
            (State::Event(a), State::Event(b)) => event_acquired(a, b),
            (State::Semaphore(a), State::Semaphore(b)) => semaphore_acquired(a, b),
            (State::Mutex(a), State::Mutex(b)) => mutex_acquired(a, thread, b),
            _ => false,
        }
    }
}

/// Match the Rust slice to one process's ledger. Separate object identities
/// exclude aliased handles, a stricter domain than the public binding.
#[logic(open)]
pub fn wait_set(handles: &[HANDLE], process: Int, entries: Seq<Snapshot>) -> bool {
    pearlite! {
        0 < entries.len() && entries.len() <= MAXIMUM_WAIT_OBJECTS@
        && entries.len() == handles@.len()
        && (forall<i: Int> 0 <= i && i < entries.len() ==>
            open_entry(entries[i].handle) && entries[i].handle.slot.authority == process
            && entries[i].handle.slot.raw == handles@[i] && valid_state(entries[i].state))
        && (forall<i: Int, j: Int> 0 <= i && i < j && j < entries.len() ==>
            !same_key(entries[i].handle, entries[j].handle)
            && entries[i].handle.object != entries[j].handle.object)
    }
}

/// Successful wait-any. The first ready position determines both the
/// returned index and the only state transition allowed in this step.
#[logic(open)]
pub fn wait_any(
    before: Seq<Snapshot>,
    thread: Int,
    index: Int,
    status: WAIT_EVENT,
    after: Seq<Snapshot>,
) -> bool {
    pearlite! {
        0 <= thread && 0 <= index && index < before.len() && after.len() == before.len()
        && (forall<i: Int> 0 <= i && i < index ==> !ready(before[i].state, thread))
        && acquired(before[index], thread, after[index])
        && (forall<i: Int> 0 <= i && i < before.len() && i != index ==> before[i] == after[i])
        && status.0@ == index + (if abandoned(before[index].state) {
            WAIT_ABANDONED_0.0@
        } else { WAIT_OBJECT_0.0@ })
    }
}

/// Successful wait-all. A status in the abandoned range says that at least
/// one mutex was abandoned. It need not identify a particular mutex.
#[logic(open)]
pub fn wait_all(
    before: Seq<Snapshot>,
    thread: Int,
    status: WAIT_EVENT,
    after: Seq<Snapshot>,
) -> bool {
    pearlite! {
        0 <= thread && 0 < before.len() && after.len() == before.len()
        && (forall<i: Int> 0 <= i && i < before.len() ==> acquired(before[i], thread, after[i]))
        && (if (exists<i: Int> 0 <= i && i < before.len() && abandoned(before[i].state)) {
            WAIT_ABANDONED_0.0@ <= status.0@ && status.0@ < WAIT_ABANDONED_0.0@ + before.len()
        } else {
            WAIT_OBJECT_0.0@ <= status.0@ && status.0@ < WAIT_OBJECT_0.0@ + before.len()
        })
    }
}

/// Timeout at a stable observation. Wait-all cannot partially consume entries.
#[logic(open)]
pub fn wait_timeout(
    before: Seq<Snapshot>,
    thread: Int,
    all: bool,
    timeout: u32,
    status: WAIT_EVENT,
    after: Seq<Snapshot>,
) -> bool {
    pearlite! {
        0 <= thread && 0 < before.len() && timeout != INFINITE && status == WAIT_TIMEOUT
        && after == before
        && (if all {
            exists<i: Int> 0 <= i && i < before.len() && !ready(before[i].state, thread)
        } else {
            forall<i: Int> 0 <= i && i < before.len() ==> !ready(before[i].state, thread)
        })
    }
}

/// A serialized WaitForMultipleObjects observation. There is deliberately no
/// successful history step for WAIT_FAILED. A timeout consumes no object.
#[logic(open)]
pub fn observed_wait(
    handles: &[HANDLE],
    process: Int,
    thread: Int,
    all: bool,
    timeout: u32,
    status: WAIT_EVENT,
    before: Seq<Snapshot>,
    after: Seq<Snapshot>,
) -> bool {
    pearlite! {
        wait_set(handles, process, before)
        && (if status == WAIT_TIMEOUT {
            wait_timeout(before, thread, all, timeout, status, after)
        } else if all {
            wait_all(before, thread, status, after)
        } else {
            exists<i: Int> wait_any(before, thread, i, status, after)
        })
    }
}

#[logic(open)]
#[requires(semaphore_release(a, amount, ok, previous, b))]
#[requires(a.count + amount@ > a.maximum)]
#[ensures(!ok && a == b && previous == None)]
pub fn semaphore_overflow_preserves_state(
    a: Semaphore,
    amount: i32,
    ok: bool,
    previous: Option<i32>,
    b: Semaphore,
) {
}

#[logic(open)]
#[requires(semaphore_acquired(a, b))]
#[ensures(bounded(b) && b.count < a.count)]
#[ensures(a.count == 1 ==> b.count == 0)]
pub fn semaphore_wait_consumes_one(a: Semaphore, b: Semaphore) {}

#[logic(open)]
#[requires(a.manual && event_acquired(a, b))]
#[ensures(a == b && event_acquired(b, b))]
pub fn manual_event_persists(a: Event, b: Event) {}

#[logic(open)]
#[requires(!a.manual && event_acquired(a, b))]
#[ensures(!b.signaled && !event_acquired(b, c))]
pub fn auto_event_consumed(a: Event, b: Event, c: Event) {}

#[logic(open)]
#[requires(mutex_release(a, thread, true, b) && 1 < a.depth)]
#[ensures(valid_mutex(b) && b.owner == Some(thread) && 0 < b.depth)]
pub fn recursive_mutex_still_owned(a: Mutex, thread: Int, b: Mutex) {}

#[logic(open)]
#[requires(abandon(a, former, b) && mutex_acquired(b, thread, c))]
#[ensures(c.owner == Some(thread) && c.depth == 1 && !c.abandoned)]
pub fn abandoned_mutex_transfers_ownership(a: Mutex, former: Int, b: Mutex, thread: Int, c: Mutex) {
}
