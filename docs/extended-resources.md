# Memory, files and synchronization contracts

These 61 proof-only specifications target Microsoft's `windows = 0.101.0`.
Select the individual features below or `all-contracts`. A separate Creusot 0.16
consumer translated one call per function for `x86_64-pc-windows-gnu` with
`deny(creusot::contractless_external_function)`. The 61 Coma files contained
all 36 preconditions and 77 postconditions, including calls specialized to
`PCSTR` and `PCWSTR`. This checks attachment. Native behavior remains a trusted
assumption, outside the property runner.

| Feature | Source | APIs | Scope |
| --- | --- | ---: | --- |
| `proof-memory` | [Heaps and blocks](../specs/src/windows/Win32/System/Memory/heap.rs) | 10 | Process heap, private heaps, local and global allocations |
| `proof-memory` | [Pages](../specs/src/windows/Win32/System/Memory/pages.rs) | 7 | Prefix length, information size, notification and mapping handles |
| `proof-storage` | [Metadata](../specs/src/windows/Win32/Storage/FileSystem/metadata.rs) | 6 | Time comparison, file and drive types, attributes |
| `proof-storage` | [Open and enumerate](../specs/src/windows/Win32/Storage/FileSystem/open.rs) | 7 | Files, change notifications and volume searches |
| `proof-storage` | [Paths](../specs/src/windows/Win32/Storage/FileSystem/paths.rs) | 7 | Output bounds and terminators in ANSI and wide buffers |
| `proof-threading` | [Process and thread](../specs/src/windows/Win32/System/Threading/process.rs) | 8 | Pseudo handles, IDs, priorities and opening handles |
| `proof-threading` | [Synchronization](../specs/src/windows/Win32/System/Threading/sync.rs) | 9 | Events, mutexes, semaphores, waitable timers and timer queues |
| `proof-threading` | [Waits](../specs/src/windows/Win32/System/Threading/wait.rs) | 7 | Wait statuses, array indices and alertable returns |

## What success establishes

For all 30 functions returning `Result<HANDLE>`, `Result<HGLOBAL>` or
`Result<HLOCAL>` in these files, the Rust binding tests `is_invalid()` before
returning `Ok`. The [pinned handle definitions][handles] reject both zero and
the all-ones address. This explains the two checks in each success branch.
Examples include [GetProcessHeap][heap], [CreateFileW][file] and
[CreateEventW][event]. Errors carry no assumed error code.

A non-sentinel value supplies no proof of ownership, rights, liveness or
identity across reuse. In particular, keep the process heap borrowed, use
`FindClose`, `FindCloseChangeNotification` or `FindVolumeClose` for the
corresponding searches and the timer queue deletion API for a queue. Named
creation may reopen an existing object whose state differs from the requested
initial state. Keep [resource histories and permissions](resource-models.md)
separate. No contract here manufactures a permission, retires a slot or
promises that an old allocation address survives reallocation.

## Native assumptions and limits

- **Memory.** [RtlCompareMemory][compare] returns a matching prefix length
  bounded by both supplied ranges' common byte count. Equal pointers give the
  full count under stable reads. [VirtualQuery][query] and [VirtualQueryEx][query-ex]
  report bytes returned in the information record. The reported region's size
  is unrelated. The caller must independently establish readable inputs,
  correctly aligned and writable outputs, capacity, aliasing discipline and
  stability. See [allocation models](extended-io.md) for conditional initialization and lifetime facts.
- **Metadata.** [CompareFileTime][times] admits three outcomes and gives zero
  for a single stable record compared with itself. [Drive type][drive] and
  [file type][type] include unknown outcomes. [GetFileAttributes][attributes]
  permits the all-ones failure sentinel. The normal-bit rule assumes a provider
  honoring the [documented attribute sets][bits], where normal occurs alone.
  No claim is made about file existence after the observation.
- **Buffers.** Slice lengths must fit the binding's checked DWORD conversion.
  [Final paths][final], [temporary paths (ANSI)][temp] and [GetTempPath2][temp2]
  locate a terminator only for a positive count strictly below capacity.
  The [drive list][drives] includes an extra terminator. A successful
  [volume search][volume] has a terminator within the slice. Counts use
  bytes for ANSI and UTF-16 code units for wide calls. There is no guarantee
  about untouched bytes, well-formed Unicode, a usable directory or availability
  of newer exports. The ANSI final-path convention excludes Vista and Server 2008.
- **Processes.** Ordinary user-mode [process][pid] and [thread][tid] IDs
  are assumed nonzero. [OpenProcess][open] rejects process zero. Pseudo
  handles for the [calling process][process] and [calling thread][thread]
  are non-null, context-dependent and require no close. Avoid assuming a
  fixed numeric encoding or a stable ID after termination. [Process priority][priority]
  includes zero on failure. [Thread priority][thread-priority] allows
  intermediate realtime values and the error sentinel.
- **Waits.** The [single][one], [multiple][many], [extended][many-ex] and
  [signal-and-wait][signal] contracts distinguish object and abandoned-mutex
  results from `WAIT_TIMEOUT` and `WAIT_FAILED`. An infinite wait excludes timeout. Multi-object arrays contain
  at least one entry and at most `MAXIMUM_WAIT_OBJECTS` entries. The caller
  must keep distinct suitable handles live for the entire wait. An I/O completion result requires an alertable wait, including
  [SleepEx][sleep]. [Input idle][idle] has its own status set. No contract
  guarantees progress, atomic signaling, exclusion, callback safety or
  persistence of observed state.

All calls retain the native API's safety obligations, including valid names,
security descriptors, object kinds, access masks, handle lifetimes and callback
or concurrency constraints. The listed preconditions restrict the modeled
domain and cover only part of those obligations.

[handles]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Foundation/mod.rs#L5291-L5498
[heap]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Memory/mod.rs#L121-L125
[file]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Storage/FileSystem/mod.rs#L383-L390
[event]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Threading/mod.rs#L271-L278
[compare]: https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlcomparememory
[query]: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-virtualquery
[query-ex]: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-virtualqueryex
[times]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-comparefiletime
[drive]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getdrivetypew
[type]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfiletype
[attributes]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfileattributesw
[bits]: https://learn.microsoft.com/windows/win32/fileio/file-attribute-constants
[final]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew
[temp]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-gettemppathw
[temp2]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-gettemppath2w
[drives]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getlogicaldrivestringsw
[volume]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstvolumew
[pid]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentprocessid
[tid]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentthreadid
[open]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-openprocess
[process]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentprocess
[thread]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentthread
[priority]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getpriorityclass
[thread-priority]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getthreadpriority
[one]: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject
[many]: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects
[many-ex]: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjectsex
[signal]: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-signalobjectandwait
[sleep]: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-sleepex
[idle]: https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-waitforinputidle
