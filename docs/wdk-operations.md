# Driver kit contracts and observation models

The six WDK features supply 337 free-function declarations for
`windows = 0.101.0`. The [survey](windows-inventory.md) records 2,641 WDK
free functions. Declaration coverage leaves 2,304 absent. The
[models](../specs/src/models/wdk.rs) support explicit reasoning about data
and resource histories. The [native runner](native-runner.md)
exercises 57 user-mode RTL exports and two Foundation operations on owned
objects. Kernel-only routines require a driver test environment.

The [documented kernel result range](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlrandomex)
cannot be assumed for the `ntdll.dll` imports. Both tested hosts returned
values outside that range for `RtlRandom` and `RtlRandomEx`. For example,
[build 20348](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51937307996/job/160579693570)
returned `0xac166ac1` from `RtlRandomEx` with input seed `0x7fffb80b`.
Both declarations retain seed requirements only. The runner records the
input and output of out-of-range observations without assuming a sequence.

| Feature | Declarations | Examples of guarantees |
| --- | ---: | --- |
| [wdk-bit-scan](../specs/src/windows/Wdk/System/SystemServices/bit_scan.rs) | 2 | Set-bit indices and the zero sentinel |
| [wdk-services](../specs/src/windows/Wdk/System/SystemServices/operations.rs) | 33 | Exact pointer-width population, bounded processor groups, ordinal ordering, integer conversion status and disjoint bitmap runs |
| [wdk-files](../specs/src/windows/Wdk/Storage/FileSystem/operations.rs) | 14 | Epoch conversion across the entire unsigned range, SID lengths and offsets, allocation and copy errors, selected status mappings |
| [wdk-kernel](../specs/src/windows/Wdk/System/SystemServices/kernel.rs) | 48 | CLFS field limits, dispatcher waits, counters, thread priorities, PCI transfer bounds, counted strings and [security descriptors](../specs/src/windows/Wdk/Storage/FileSystem/kernel.rs) |
| [wdk-native](../specs/src/windows/Wdk/System) | 92 | Both Foundation calls, 6 memory calls, 50 registry calls, 6 system information calls, 24 threading calls and 4 virtual HID calls |
| [wdk-wfp](../specs/src/windows/Wdk/NetworkManagement/WindowsFilteringPlatform/operations.rs) | 148 | Filter engine state, required and optional output slots, handle sentinels, option and count domains, return-code families |

A declaration counts once regardless of how much behavior it captures.
Arithmetic equations completely determine some results. Many stateful calls
constrain only the arguments and status family. These clauses can admit an
implementation that always reports an error. Read each declaration before
using it to justify program behavior.

## Using the models

**Bitmap search.** Establish the header and backing slice under exclusive
access. `bitmap_view` ties the bit sequence to a permission for the backing
words, excluding trailing padding. `found` characterizes whether a requested
positive run exists. `find_and_flip` takes before and after observations,
allows any qualifying run, preserves every other bit, and requires unchanged
state on failure. Keep the same lock throughout. The search hint does not
specify which qualifying run must win. See
[RtlFindSetBitsAndClear](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindsetbitsandclear),
[RtlFindClearRuns](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindclearruns)
and [RtlNumberOfSetBitsUlongPtr](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlnumberofsetbitsulongptr).

**Security identifiers.** `sid_view` decodes a permission-backed byte slice
as a revision-one [SID](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_sid).
The six-byte identifier authority is big-endian. The count bounds the
little-endian DWORD subauthorities. [RtlSubAuthoritySid](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlsubauthoritysid)
does not check the actual count. The caller must establish the allocation
extent and index before accessing the computed address. Initializing a
[SID header](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlinitializesid)
leaves the RID values to the caller. The
[ReactOS ntdll tests](https://doxygen.reactos.org/db/d97/modules_2rostests_2winetests_2ntdll_2rtl_8c_source.html#l00706)
exercise zero and nine subauthorities on the older eight-argument allocator.
The test explicitly disables invalid-pointer examples. Treat those examples
as unsafe and keep the mandatory input and output slots. The
[initializer tests](https://doxygen.reactos.org/db/d97/modules_2rostests_2winetests_2ntdll_2rtl_8c_source.html#l03777)
accept 15 subauthorities and expect STATUS_INVALID_PARAMETER at 16.
The portable checks exercise every byte-sized count against the two
different status relations.

**Counted strings.** `precedes` models the sign of a counted UTF-16
comparison including embedded zeroes, with explicit ASCII folding on the
case-insensitive subset. The
[ReactOS comparison](https://doxygen.reactos.org/d3/de2/sdk_2lib_2rtl_2wine_2locale_8c_source.html#l00785)
illustrates the length and first-difference cases. Non-ASCII folding depends
on host tables. [Integer formatting](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlint64tounicodestring)
distinguishes a bad base from buffer overflow.

**Views, records and waits.** `unmapped` retires the whole view even when
the unmap address is interior. Track a new generation after address reuse.
`key_query` records initialized bytes separately from required capacity.
A size probe can report a larger required size while initializing zero
bytes. Reuse an observation only while the same key revision and information
class remain stable. `wait_status` distinguishes a null pointer from a
pointer to a zero interval. The latter permits a timeout. See
[ZwUnmapViewOfSection](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-zwunmapviewofsection),
[ZwQueryKey](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-zwquerykey),
[ZwWaitForSingleObject](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-zwwaitforsingleobject)
and [NtWaitForSingleObject](https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntwaitforsingleobject).
Virtual HID `report` checks the report ID and exact counted bytes with a
permission. A driver using its own buffering policy also needs the
[ready callback](https://learn.microsoft.com/windows-hardware/drivers/ddi/vhf/nf-vhf-vhfreadreportsubmit).

## Filtering platform ABI and ownership

The [pinned Rust source](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/NetworkManagement/WindowsFilteringPlatform/mod.rs)
imports the three BFE functions through `fwpkclnt.sys` and the other 146
through `fwpuclnt.dll`. The WDK path projects the latter results as
`NTSTATUS` even though the DLL reports DWORD errors. Test the value for
zero. A positive Win32 error can satisfy a signed nonnegative test.
`management_result` retains low Win32 codes and high-bit failures including
WFP and RPC. This is a conservative error-domain assumption for this
projection. The three BFE routines have separate specifications. Unsubscribe
outside the callback and before driver unload.

An open session and a live, typed enumeration belong to specific
generations. Tie the observations to the handles returned by the native
calls. The `created`, `page` and `destroyed` predicates describe successful
steps. A short page exhausts the snapshot. A failed operation gives no
transition or rollback assumption. `freed` retires an observed allocation
as a unit. The optional SID and ACL outputs are interior aliases of the
descriptor. Free the descriptor once. Enumerator handles have separate
destroy routines. The void raw-pointer `FwpmFreeMemory0` remains outside
the external ledger because there is no return or Rust reference through
which to observe retirement.

Sources include the [kernel BFE subscription](https://learn.microsoft.com/windows-hardware/drivers/ddi/fwpmk/nf-fwpmk-fwpmbfestatesubscribechanges0),
[DLL session contract](https://learn.microsoft.com/windows/win32/api/fwpmu/nf-fwpmu-fwpmengineopen0),
[filter enumeration](https://learn.microsoft.com/windows/win32/api/fwpmu/nf-fwpmu-fwpmfilterenum0),
[SAL directions on security outputs](https://learn.microsoft.com/windows-hardware/drivers/ddi/fwpmk/nf-fwpmk-fwpmfiltergetsecurityinfobykey0)
and [allocation release](https://learn.microsoft.com/windows/win32/api/fwpmu/nf-fwpmu-fwpmfreememory0).

## Kernel waits, counters and comparisons

The [multiple-object wait](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-kewaitformultipleobjects)
checks for 1 to 64 objects, non-null members, distinct objects for WaitAll
and external wait blocks for more than three entries. A successful WaitAny
index and an abandoned mutex index must lie inside the supplied slice.
An indefinite [single-object wait](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-kewaitforsingleobject)
cannot time out. [Kernel-mode non-alertable waits](https://learn.microsoft.com/windows-hardware/drivers/kernel/waits-and-apcs)
exclude both user APC and alert completion. Object storage must remain
resident. The contracts cannot check the current processor mode or IRQL.

The previous [semaphore count](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-kereleasesemaphore)
plus the adjustment fits a signed LONG on normal completion. Recursive mutex
ownership can yield negative states, as in the
[ReactOS mutex tests](https://doxygen.reactos.org/d3/ddc/KeMutex_8c_source.html).
[Priority](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-kequeryprioritythread)
and [PCI transfer](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntddk/nf-ntddk-halgetbusdatabyoffset)
domains use the documented Windows ranges. PCI contracts describe the
conventional 256-byte configuration region.

[CLFS](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-clfslsncreate)
offsets are multiples of 512 and record sequences are below 512. The
comparison contracts capture self-comparison of stable LSNs and counted
strings. They assume neither a packing order for the opaque Internal field
nor inequality of values stored at distinct addresses. `unicode_content`
ties a byte-counted UNICODE_STRING to a permission for a UTF-16 slice.
`unicode_append` relates the before and after sequences, including unchanged
contents on [insufficient capacity](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlappendunicodestringtostring).

The [ACL initializer](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlcreateacl)
uses complete, aligned storage and supported revisions. Successful
[owner queries](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlgetownersecuritydescriptor)
can report a null SID. The output slot for that SID must still be a valid
writable address before the call. The same distinction applies to the
presence flags in [DACL](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlgetdaclsecuritydescriptor)
and [SACL](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlgetsaclsecuritydescriptor)
queries. Use the defaulted flag only when the corresponding
SID is present. Setting an owner or group borrows the SID storage.

## Checks and boundaries

Run the portable equation, branch, signature-pair and link-target checks
from the repository root. The second command needs the pinned Creusot and
Windows cross target and checks downstream clause attachment.

```sh
python3 scripts/wdk_checks.py
python3 scripts/check-external.py --group wdk-services --group wdk-files \
    --group wdk-native --group wdk-wfp --group wdk-bit-scan --group wdk-kernel
```

Source checks and translation do not test Windows behavior. Raw pointers
still require lifetime, extent, alignment, initialized storage and aliasing
proofs. Callers must also satisfy the documented IRQL, process context,
privileges and synchronization requirements. A relation over two supplied
snapshots cannot prove the OS produced them. Use a reviewed driver test
environment for actual kernel calls.
