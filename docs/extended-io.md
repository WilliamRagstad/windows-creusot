# File, IPC and synchronization contracts

Enable `proof-io` for these 67 free functions in `windows = 0.101.0`.
The declarations contain 102 preconditions and 83 postconditions. These
are external assumptions for verification. The runtime property runner
does not create operating-system resources for this group.

| Source | Functions | What callers can use |
| --- | ---: | --- |
| [Completion ports](../specs/src/windows/Win32/System/IO/ports.rs) | 1 | Identity on successful association with a supplied port |
| [Named pipes](../specs/src/windows/Win32/System/Pipes/pipes.rs) | 2 | Distinct A/W failure projections and the instance limit |
| [Mailslots](../specs/src/windows/Win32/System/Mailslots/mailslots.rs) | 2 | Server handle on success |
| [Console](../specs/src/windows/Win32/System/Console/console.rs) | 6 | Title termination, screen-buffer arguments and standard handles |
| [Memory](../specs/src/windows/Win32/System/Memory/mapping.rs) | 7 | File mappings and the populated prefix of a heap list |
| [Synchronization](../specs/src/windows/Win32/System/Threading/synchronization.rs) | 11 | Event, mutex, semaphore and timer handles, count and flag restrictions |
| [Multimedia scheduling](../specs/src/windows/Win32/System/Threading/multimedia.rs) | 4 | Task handles and required index pointer |
| [File acquisition and searches](../specs/src/windows/Win32/Storage/FileSystem/files.rs) | 14 | File, stream, hard-link, change and enumeration handles |
| [Volumes and device names](../specs/src/windows/Win32/Storage/FileSystem/volumes.rs) | 8 | Mount point and volume strings, device-name output bounds |
| [Path conversion and lookup](../specs/src/windows/Win32/Storage/FileSystem/path_names.rs) | 12 | Full, long, short and search paths, including size queries |

## Which handle facts survive the projection?

For all 43 functions in this group returning `Result<HANDLE>`, the pinned
bindings test `HANDLE::is_invalid()` before producing `Ok`. Success excludes
both null and the all-ones address. This is a property of the Rust projection,
even for [standard handles][std] whose entries can be redirected or stale.
No clause supplies ownership, access rights, stable identity under reuse or
a guarantee that the operation succeeds.

- [CreateIoCompletionPort][iocp] can reuse an existing port. A successful
  association returns that port. The sentinel file handle is reserved for
  creating a port without an associated file. The contract excludes a null
  handle inside `Some` so this case is distinguishable from `None`.
- [CreateNamedPipeA and CreateNamedPipeW][pipe-source] project different
  return types. The [ANSI][pipe-a] function maps the failure sentinel to
  `Err`. The [wide][pipe-w] function returns the raw handle. Both contracts
  admit positive counts above 255 to describe this particular failure.
- A [mailslot][mail] server handle may perform overlapped I/O. It carries no
  completion permission. A [file mapping][map] handle supplies no mapped
  view or read/write permission.
- Creating a named synchronization object may reopen one that already exists.
  The initial semaphore count must fit its [declared maximum][semaphore],
  but the resulting semaphore's current count can differ.
- Choose cleanup by operation. [FindFirstFileEx][find] searches use
  `FindClose`, volume mount searches use [FindVolumeMountPointClose][mount],
  and [multimedia task handles][avrt] use `AvRevertMmThreadCharacteristics`.
  Preserve local lifecycle evidence separately in the [resource model](resource-models.md).

## Counts and output buffers

The contracts bound slice lengths before the projection converts them to
a DWORD. ANSI buffers count bytes. Wide buffers count UTF-16 code units.
References to a buffer's final state use Creusot's `^` operator.

- [GetProcessHeaps][heaps] may report a total larger than capacity. Only the
  prefix limited by both the return value and the buffer length is populated
  with heap handles. The set may change immediately after the call.
- [Full][full], [long][long], [short][short] and [search][search] paths
  report successful lengths without a terminator. A required-size reply
  may exceed capacity. Only a strictly positive result below capacity
  identifies the first terminator. A positive result equal to capacity
  satisfies neither case. The optional pointer into the output
  is excluded. No clause assumes a stable current directory or file identity.
- [QueryDosDevice][dos] returns the number of characters stored and can
  return several strings. A positive result locates at least one terminator
  in the counted prefix. Earlier terminators may separate multiple names.
- [Volume GUID paths][guid] begin and end in a backslash. A successful
  [GetVolumePathName][volume-path] can omit the trailing separator in a
  buffer one character short. This separate case requires only a nonempty
  terminated prefix.
- For [current][title] and [original][original] console titles, positive
  results guarantee a terminator in the supplied nonempty slice. The
  contracts avoid deriving a precise index from a possibly truncated title.

## File sharing and enumeration

[CreateFile][create], [CreateFile2][create2] and [transacted opens][tx]
accept the documented share bits, one of five creation dispositions and
require `GENERIC_WRITE` for `TRUNCATE_EXISTING`. Zero access still permits
some metadata queries. File searches admit the standard and basic result
layouts and the [supported name and directory searches][search-ops].
A directory filter is advisory. [Stream searches][stream] require
`FindStreamInfoStandard` and zero reserved flags.

`models::allocation::shares_with_all` checks ordinary opens on the same
file against a stable client-supplied snapshot. An existing reader that
shares only reads conflicts with a new writer, even if the writer offers
every share bit. In the reverse direction, refusing read sharing conflicts
with that reader when the new open requests data access.
`sharing_conflict` proves that one denied request suffices. The client
classifies the effective read, write and delete categories after resolving
generic rights. Execute counts as read and append counts as write. An
attribute-only open occupies no category and does not participate in this
check, even when it offers no sharing. The [source matrix](reactos.md)
motivates the `attributes_do_not_conflict` lemma. Devices, writable mappings, races,
access-control checks and file-system-specific policy remain separate.

## Allocation, lock and view lifetimes

Enable `resource-models` for [these logical relations](../specs/src/models/allocation.rs).
They are available only in verification builds. The external specifications
on [heap functions](../specs/src/windows/Win32/System/Memory/heap.rs)
use `proof-memory`. They expose pointer bounds, alignment and the conditional
in-place result directly to callers. Connecting observations to the logical
relations also needs a client history and permissions. A numeric address
alone never establishes a readable allocation.

- **Heap storage.** [HeapAlloc][heap-alloc] and [HeapReAlloc][heap-resize]
  return memory aligned to twice the native word size on Win32 and Win64.
  The pinned constant for alignment is always 16, so the contract computes
  it from the target width. The size of the [requested block][heap-size]
  excludes padding. A `HeapBlock` records the allocating heap's identity,
  its own generation and one optional value per requested byte. Unknown
  bytes carry `None`. A successful resize preserves the common prefix.
  Under `HEAP_ZERO_MEMORY`, the model credits zeroes only in
  `[before.extent, new_request)`. Establish the old extent independently,
  for example from a successful `HeapSize` query on the live block.
  If that extent exceeds the old request, newly exposed bytes below
  that extent remain unknown. [The tail-checking tests][heap-padding]
  distinguish the last requested byte from allocator padding. A failed
  resize preserves the old block. Even `HEAP_REALLOC_IN_PLACE_ONLY` requires
  renewing the allocation generation on success. A successful free must
  name the allocating heap. Keep heap synchronization, exception handling
  and non-growable heap limits as independent caller obligations.
- **Movable objects.** [GlobalAlloc][global] and [LocalAlloc][local]
  can grant more capacity than requested. Their fixed forms return pointers.
  A movable zero-byte request creates a discarded handle. It cannot satisfy
  the [successful lock][lock] relation. Nested movable locks retain a stable
  address under exclusive control. A [final unlock][unlock] removes that
  address from the client record, even if no physical movement occurs.
  A zero native unlock result requires checking the last error. Fixed
  [LocalUnlock][local-unlock] has different return behavior. The client
  must exclude intervening free, reallocation and external lock changes.
  `global_count` and `local_count` match a successful [GlobalFlags][global-flags]
  or [LocalFlags][local-flags] observation to the same live handle generation
  using `GMEM_LOCKCOUNT` or `LMEM_LOCKCOUNT`. Both counts occupy one byte.
  In a [Wine case hosted by ReactOS][lock-limit], the 256th successful
  `GlobalLock` leaves the count at 255 and 255 unlocks release the address.
  The portable `legacy_lock` relation stops at the limit. The lemma
  `no_extra_lock_at_limit` rules out treating another pointer result as a
  new lock credit. Re-establish the count before continuing such a history.
- **Mapped data.** A paging-file mapping uses the all-ones handle and
  requires a nonzero maximum. A file-backed request can pass zero.
  [MapViewOfFile][view] uses an offset aligned to the system allocation
  granularity. A zero view length requests the remaining suffix. The model
  uses the actual section maximum because a named mapping can already
  exist. [Unmapping][unmap] retires the view at its original base,
  independently of the creating handle. Section protection, page commitment,
  copy-on-write and I/O faults still require separate evidence.

### Evidence and counterexamples

The pinned [heap SAL declarations][heap-sal] advertise writable byte counts
on allocation and the [full-path declaration][path-sal] records the
strict success guard and the initialized count including the terminator.
[GlobalAlloc SAL][global-sal] also describes a writable count. Its movable
result still needs a lock before the address can be used.

The ReactOS tree contains Wine cases for [zeroing and in-place growth][heap-tests],
[discarded and fixed blocks][global-tests] and a [volume GUID prefix][volume-tests].
The [native final-path tests][final-tests] check a short buffer and the
successful count separately. These source examples inform the obligations.
No property assumes the particular drive letter, last error, an unchanged
short buffer, or success of an allocation.

## Caller obligations and omissions

These preconditions cover a subset of the native safety rules. Independently
check pointer validity, lifetime, alignment, buffer capacity, aliasing,
string termination, rights, object state, flag combinations and supported
Windows versions. The transactional path and file declarations cover
existing bindings and assume a supported transaction context.

The Rust projections of `ReadFile` and `WriteFile` expose transfer counts
through raw pointers. The [overlapped resource model](resource-models.md)
tracks reservations until completion. The client must establish the actual
transfer count and associate the completion with the correct submission.

[std]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Console/mod.rs#L327-L331
[iocp]: https://learn.microsoft.com/windows/win32/api/ioapiset/nf-ioapiset-createiocompletionport
[pipe-source]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Pipes/mod.rs#L25-L41
[pipe-a]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-createnamedpipea
[pipe-w]: https://learn.microsoft.com/windows/win32/api/namedpipeapi/nf-namedpipeapi-createnamedpipew
[mail]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-createmailslotw
[map]: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-createfilemapping2
[semaphore]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-createsemaphoreexa
[find]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstfileexw
[mount]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-findfirstvolumemountpointw
[avrt]: https://learn.microsoft.com/windows/win32/api/avrt/nf-avrt-avsetmmthreadcharacteristicsw
[heaps]: https://learn.microsoft.com/windows/win32/api/heapapi/nf-heapapi-getprocessheaps
[full]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfullpathnamew
[long]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getlongpathnamew
[short]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getshortpathnamew
[search]: https://learn.microsoft.com/windows/win32/api/processenv/nf-processenv-searchpathw
[dos]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-querydosdevicew
[title]: https://learn.microsoft.com/windows/console/getconsoletitle
[original]: https://learn.microsoft.com/windows/console/getconsoleoriginaltitle

[guid]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumenameforvolumemountpointw
[volume-path]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamew
[create]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
[create2]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfile2
[tx]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-createfiletransactedw
[search-ops]: https://learn.microsoft.com/windows/win32/api/minwinbase/ne-minwinbase-findex_search_ops
[stream]: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirststreamw
[heap-alloc]: https://learn.microsoft.com/windows/win32/api/heapapi/nf-heapapi-heapalloc
[heap-resize]: https://learn.microsoft.com/windows/win32/api/heapapi/nf-heapapi-heaprealloc
[heap-size]: https://learn.microsoft.com/windows/win32/api/heapapi/nf-heapapi-heapsize
[global]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalalloc
[local]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-localalloc
[lock]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globallock
[global-flags]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalflags
[local-flags]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-localflags
[lock-limit]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/heap.c#L1610-L1632
[unlock]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalunlock
[local-unlock]: https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-localunlock
[view]: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-mapviewoffile
[unmap]: https://learn.microsoft.com/windows/win32/api/memoryapi/nf-memoryapi-unmapviewoffile
[heap-sal]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/heapapi.h#L73-L97
[path-sal]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/fileapi.h#L737-L746
[global-sal]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/WinBase.h#L1088-L1097
[heap-tests]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/heap.c#L382-L400
[global-tests]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/heap.c#L2305-L2329
[volume-tests]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/volume.c#L281-L291
[final-tests]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/apitests/kernel32/GetFinalPathNameByHandle.c#L79-L118
[heap-padding]: https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/heap.c#L3478-L3498
