# Foundation, error translation and system query contracts

The `proof-foundation` feature supplies 53 additional external specifications
with 38 preconditions and 84 postconditions. These calls remain outside the
native property runner. The contracts describe observations through the
`windows` 0.101.0 projection. They do not prove that a pointer is live, a
handle is owned or an operation has been authorized.

| Family | Functions | Scope |
| --- | ---: | --- |
| [Local and global release](../specs/src/windows/Win32/Foundation/release.rs) | 2 | Native null convention and the projected result |
| [SID length](../specs/src/windows/Win32/Security/sid_length.rs) | 1 | Alignment and range for a valid SID |
| [System policy](../specs/src/windows/Win32/System/SystemInformation/policy.rs) | 1 | The four documented [DEP policy values](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getsystemdeppolicy) |
| [Modules](../specs/src/windows/Win32/System/LibraryLoader/modules.rs) | 11 | Module handles, reserved arguments, path lengths and termination |
| [Resources](../specs/src/windows/Win32/System/LibraryLoader/resources.rs) | 6 | Update handles, ANSI resource lookup, load and legacy free |
| [Atoms](../specs/src/windows/Win32/System/DataExchange/atoms.rs) | 6 | Deletion results, copied lengths and integer atom names |
| [Profile reads](../specs/src/windows/Win32/System/WindowsProgramming/profiles.rs) | 10 | Size limits, required buffer and space for terminators |
| [Process names](../specs/src/windows/Win32/System/ProcessStatus/process_names.rs) | 16 | Four queries, each in ANSI and wide form through both PSAPI and K32 |

## Return projections

[LocalFree](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-localfree)
returns null on success and the allocation handle on failure. Native
[GlobalFree](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalfree)
uses the same convention. The [pinned Foundation bindings][foundation]
expose the former as `HLOCAL` but turn the latter into `Result<HGLOBAL>`
using `is_invalid()`. A null native result therefore takes the Rust error
branch. An `Ok` from this projection cannot establish that the object was
freed. Reclamation, reuse, and invalidating outstanding borrows need separate
resource reasoning.

The [loader projection][loader] rejects null for `HMODULE` and both null and
the all-ones sentinel for `HANDLE`, `HRSRC` and `HGLOBAL` on the checked
`Result` paths. The returned module from
[GetModuleHandle](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulehandlew)
has no additional reference credit. An update handle has its own completion
protocol. The handle returned by
[LoadResource](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-loadresource)
is tied to its module. Do not treat it as a `GlobalAlloc` block.
[FreeResource](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-freeresource)
is a legacy compatibility export returning false on modern Windows.

## Buffer and integer domains

- The [SID header](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-sid)
  has two one-byte fields and a six-byte authority. Each subauthority adds
  four bytes. The domain ends at `SID_MAX_SUB_AUTHORITIES`, giving a maximum
  of `SECURITY_MAX_SID_SIZE` bytes. [GetLengthSid](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-getlengthsid)
  requires a valid SID. The native caller must separately establish validity,
  readable storage and stable contents. A raw pointer check alone proves none
  of these.
- [DeleteAtom](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-deleteatom)
  may return the input on failure.
  [GlobalDeleteAtom](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globaldeleteatom)
  returns zero regardless of success. For a successful
  [integer atom name](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getatomnamew)
  lookup, the leading number sign has code 35. The string generation and
  lifetime of a particular local or global atom remain unspecified.
- [GetModuleFileName](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulefilenamew)
  can return the capacity on truncation.
  [GetDllDirectory](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getdlldirectoryw)
  can return a larger required size. Only a strictly positive result below
  the final capacity locates the terminator in these contracts.
- [Profile strings](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getprofilestringw)
  and [sections](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getprivateprofilesectionw)
  have different truncation conventions. The reviewed domain requires room
  for two terminators and a representable DWORD count. No clause assumes
  the presence, source or contents of a key.
- [Mapped path](https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getmappedfilenamew),
  [module base name](https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getmodulebasenamew),
  [module path](https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getmodulefilenameexw)
  and [process image](https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getprocessimagefilenamew)
  clauses bound copies in destination elements and allow zero or truncation.
  The PSAPI and K32 exports have different Rust paths but share these four
  behaviors. Module lists may change during a query.

[foundation]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Foundation/mod.rs
[loader]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/LibraryLoader/mod.rs

## Scalar cases for the property runner

Two additional specifications use separate feature gates. Select
[`security`](../specs/src/windows/Win32/Security/sid.rs) for SID size or
[`foundation-status`](../specs/src/windows/Win32/Foundation/status.rs)
for the status conversion. Both are part of `all-contracts`. The portable
compiler resolves [named SDK constants](bindings.md#named-constants) when
building the strategies and evaluating each guard.

[GetSidLengthRequired](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-getsidlengthrequired)
computes the byte count directly from the subauthority count. This is a
separate arithmetic contract from the pointer-based query above.

[RtlNtStatusToDosError](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlntstatustodoserror)
converts an NT status to a system error. The selected cases below use
the exact values of the [pinned constants][foundation] and the corresponding
expectations from the repository's pinned ReactOS compatibility tests.
The last column links each expectation to the specific test line. These
are hypotheses for Windows validation. Compatibility tests alone cannot
establish a Windows guarantee. No rule is inferred for an unlisted status,
no reverse lookup is assumed, and the guards use the signed 32-bit view of
each status bit pattern.

| NT status | Bits | System error | Value | Test line |
| --- | --- | --- | ---: | ---: |
| `STATUS_SUCCESS` | `0x00000000` | `NO_ERROR` | 0 | [519](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L519) |
| `STATUS_PENDING` | `0x00000103` | `ERROR_IO_PENDING` | 997 | [190](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L190) |
| `STATUS_BUFFER_OVERFLOW` | `0x80000005` | `ERROR_MORE_DATA` | 234 | [193](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L193) |
| `STATUS_NO_MORE_FILES` | `0x80000006` | `ERROR_NO_MORE_FILES` | 18 | [195](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L195) |
| `STATUS_UNSUCCESSFUL` | `0xC0000001` | `ERROR_GEN_FAILURE` | 31 | [204](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L204) |
| `STATUS_NOT_IMPLEMENTED` | `0xC0000002` | `ERROR_INVALID_FUNCTION` | 1 | [206](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L206) |
| `STATUS_INVALID_HANDLE` | `0xC0000008` | `ERROR_INVALID_HANDLE` | 6 | [225](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L225) |
| `STATUS_INVALID_PARAMETER` | `0xC000000D` | `ERROR_INVALID_PARAMETER` | 87 | [234](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L234) |
| `STATUS_NO_SUCH_FILE` | `0xC000000F` | `ERROR_FILE_NOT_FOUND` | 2 | [255](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L255) |
| `STATUS_END_OF_FILE` | `0xC0000011` | `ERROR_HANDLE_EOF` | 38 | [259](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L259) |
| `STATUS_NO_MEMORY` | `0xC0000017` | `ERROR_NOT_ENOUGH_MEMORY` | 8 | [269](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L269) |
| `STATUS_ACCESS_DENIED` | `0xC0000022` | `ERROR_ACCESS_DENIED` | 5 | [281](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L281) |
| `STATUS_PRIVILEGE_NOT_HELD` | `0xC0000061` | `ERROR_PRIVILEGE_NOT_HELD` | 1314 | [290](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L290) |
| `STATUS_BUFFER_TOO_SMALL` | `0xC0000023` | `ERROR_INSUFFICIENT_BUFFER` | 122 | [316](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L316) |
| `STATUS_OBJECT_NAME_NOT_FOUND` | `0xC0000034` | `ERROR_FILE_NOT_FOUND` | 2 | [326](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L326) |
| `STATUS_OBJECT_NAME_COLLISION` | `0xC0000035` | `ERROR_ALREADY_EXISTS` | 183 | [327](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L327) |
| `STATUS_OBJECT_PATH_NOT_FOUND` | `0xC000003A` | `ERROR_PATH_NOT_FOUND` | 3 | [330](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L330) |
| `STATUS_SHARING_VIOLATION` | `0xC0000043` | `ERROR_SHARING_VIOLATION` | 32 | [341](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L341) |
| `STATUS_DISK_FULL` | `0xC000007F` | `ERROR_DISK_FULL` | 112 | [347](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L347) |
| `STATUS_FILE_LOCK_CONFLICT` | `0xC0000054` | `ERROR_LOCK_VIOLATION` | 33 | [349](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L349) |
| `STATUS_NOT_SUPPORTED` | `0xC00000BB` | `ERROR_NOT_SUPPORTED` | 50 | [439](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L439) |
| `STATUS_PIPE_BROKEN` | `0xC000014B` | `ERROR_BROKEN_PIPE` | 109 | [509](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L509) |
| `STATUS_DIRECTORY_NOT_EMPTY` | `0xC0000101` | `ERROR_DIR_NOT_EMPTY` | 145 | [510](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L510) |
| `STATUS_CANCELLED` | `0xC0000120` | `ERROR_OPERATION_ABORTED` | 995 | [513](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ntdll/error.c#L513) |
