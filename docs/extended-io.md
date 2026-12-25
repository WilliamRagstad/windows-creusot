# File, IPC and synchronization contracts

Enable `proof-io` for these 67 free functions in `windows = 0.101.0`.
The declarations contain 67 preconditions and 83 postconditions. These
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
  identifies the terminator index. The optional pointer into the output
  is excluded. No clause assumes a stable current directory or file identity.
- [QueryDosDevice][dos] returns the number of characters stored and can
  return several strings. The contract bounds this count without inferring
  that the first terminator is the last character.
- For [current][title] and [original][original] console titles, positive
  results guarantee a terminator in the supplied nonempty slice. The
  contracts avoid deriving a precise index from a possibly truncated title.

## Caller obligations and omissions

These preconditions cover a subset of the native safety rules. Independently
check pointer validity, lifetime, alignment, buffer capacity, aliasing,
string termination, rights, object state, flag combinations and supported
Windows versions. The transactional path and file declarations cover
existing bindings and assume a supported transaction context.

The Rust projections of `ReadFile` and `WriteFile` expose transfer counts
through raw pointers. The current model lacks permission to inspect those
outputs or a completion protocol to establish when asynchronous buffers
can be reused. Neither operation has a transfer-count contract here.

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
