# Synchronization histories

Use [`models::synchronization`](../specs/src/models/synchronization.rs) with
`resource-models` during Creusot verification. These predicates describe an
individual state transition. The client must establish a stable snapshot
or place the step in a history that accounts for competing threads. For
example, another waiter may consume a new semaphore credit before the
releasing thread returns. These models add no runtime lock or counter.

## Apply a wait

1. Associate each handle with its [lifetime and kernel object](resource-models.md).
   Use distinct logical identities for thread lifetimes even when Windows
   reuses the numeric thread ID. Establish access rights and protect each
   handle from concurrent close.
2. Relate the exact input slice to the ordered `Snapshot` sequence.
   `wait_set` requires one process, valid states, at most
   `MAXIMUM_WAIT_OBJECTS` entries and no repeated handle. The model also
   excludes two handles to one object so that consuming a single position
   cannot silently modify another.
3. Use `observed_wait` for a successful or timed-out
   [WaitForMultipleObjects](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects).
   Match the snapshots immediately around the decision. For an isolated
   zero-timeout poll these can be the states before and after the call.
   A blocking wait may require intervening transitions. Handle `WAIT_FAILED`
   separately. No transition predicts scheduling, fairness or termination.

| Outcome | Constraint |
| --- | --- |
| Wait for any | The first ready position selects the status offset. Only that position is consumed. |
| Wait for all | All acquisitions occur together. A status in the abandoned range indicates at least one abandoned mutex. It does not identify which one. |
| Timeout | The timeout is finite. At the observed decision, no entry is ready for wait-any, or at least one is unavailable for wait-all. No entry is consumed. |

The [SDK declaration](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/synchapi.h#L746-L754)
ties the handle array to its element count through `_In_reads_(nCount)`.
The Rust projection obtains the count from the slice. The
[ReactOS-hosted Wine test](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/sync.c#L1398-L1426)
sets all entries ready. Its first manual event wins twice. After reset,
successive waits consume the remaining automatic events in index order.
This example exercises the selection rule without requiring any timing
assumption about other waiters.

## Object transitions

- [Events](https://learn.microsoft.com/en-us/windows/win32/sync/event-objects)
  retain their reset policy. `set_signal` models the successful SetEvent or
  ResetEvent update. Repeated sets cannot accumulate credits.
  `manual_event_persists` and `auto_event_consumed` cover the two outcomes
  of a successful wait.
- [Semaphores](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-releasesemaphore)
  have a positive, fixed signed maximum. For an authorized release with a
  positive amount and no unrelated failure, `semaphore_release` records the
  previous count if observed on success. On overflow the count and maximum
  are unchanged. `previous == None` on failure means no output is asserted.
  The [SAL declarations](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/synchapi.h#L319-L347)
  mark this output optional. The [Wine sample](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/sync.c#L157-L172)
  compares full and depleted semaphores. The lemmas
  `semaphore_overflow_preserves_state` and `semaphore_wait_consumes_one`
  separate release failure from successful consumption.
- [Mutexes](https://learn.microsoft.com/en-us/windows/win32/sync/mutex-objects)
  track the owner and recursive acquisition depth. A non-owner's
  [ReleaseMutex](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-releasemutex)
  fails. The [sample](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/sync.c#L257-L304)
  acquires through different handles and eventually checks an extra release.
  `recursive_mutex_still_owned` preserves ownership while depth remains
  positive. On owner termination `abandon` clears the owner and marks the
  mutex abandoned. `abandoned_mutex_transfers_ownership` gives the next
  acquirer depth one. The caller must independently validate any protected
  data before reuse.

The cited samples are source observations. The lemmas establish consequences
of the stated relations. Neither creates authority to act on a Windows object.
