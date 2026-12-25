# Memory and resource models

Enable `resource-models` on `windows-creusot` in the verification build. The
[resource module](../specs/src/models/resource.rs) is available under
`windows_creusot::models::resource` on Windows with `cfg(creusot)`. The models
are logical predicates that a client can use to describe an operation. Their
definitions add no Win32 calls, runtime tracking, automatic ownership claims
or new trusted axioms.

The [independent verification client](../tests/consumer/src/histories.rs)
combines several transitions per proof. These examples use no runtime state.

| Client goal | Observations the client supplies | What follows |
| --- | --- | --- |
| `cancel_then_reuse` | Successful cancellation request, terminal result, then new reservations at both original addresses | Both reservations were live after cancellation. Neither the old buffer generation nor the request matches the new submission |
| `nested_unlock` | Two successful movable locks below saturation, followed by two successful unlocks with no other changes | The two pointers agree. The first unlock retains the address and the second revokes it |
| `semaphore_round_trip` | Successful acquisition and a valid one-unit release in an isolated history | The release fits, restores the initial count and reports the intermediate count if observed |

## T3 — memory, text and files

`within(capacity, start, count)` uses mathematical integers. A range may end
at capacity and a zero-length suffix is valid. Use one unit throughout.
`region_contains` measures bytes, `readable_wide` measures UTF-16 code units.
The `rebase` lemma composes nested bounds.

| Predicate | Evidence it consumes | Meaning |
| --- | --- | --- |
| `readable_bytes`, `readable_wide` | `PCSTR` or `PCWSTR`, a Creusot `Perm` for an initialized slice, a count | The pointer matches the start of the permitted slice with provenance and the count fits |
| `byte_z_at`, `wide_z_at` | Slice and end index | First zero at that index, excluding it from the logical length |
| `readable_byte_z`, `readable_utf16_z` | Slice permission and terminated prefix | The terminator also fits. The UTF-16 variant additionally requires paired surrogates |
| `wide_destination` | `PWSTR` and an exclusive initialized slice permission | The requested capacity fits the borrowed allocation |
| `send_buffer` | `WSABUF` and byte slice permission | A single initialized outbound buffer covers its advertised length |
| `region_contains` | `MEMORY_BASIC_INFORMATION` snapshot | The relative byte range fits the reported region |
| `within_eof`, `matching_eof` | `FILE_STANDARD_INFO`, optionally `FILE_END_OF_FILE_INFO` | A regular-file range fits the observed EOF or an EOF request matches a fresh observation |

For example, the code units `[0xD83D, 0xDE00, 0]` satisfy both
`utf16_prefix(units, 2)` and `wide_z_at(units, 2)`. Truncating the prefix
to one unit splits the surrogate pair. A Windows wide string can contain
unpaired surrogates, so choose the stronger predicate only when the API
requires Unicode validity. Counted strings may contain embedded zeros.

A permission must come from an actual borrow or equivalent verified
construction. Keep it alive and, for writes, exclusively borrowed for the
entire operation. A [VirtualQuery](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualquery)
snapshot alone cannot establish provenance, access rights or freedom from
concurrent changes. Handle nullable query buffers as a separate case.

## T4 — resource history

A `Slot<T>` records a raw value, an authority such as a process, a generation
and a liveness bit. The client must tie records to a consistent history.
Anyone can describe a record in logic, so a record alone cannot confer
ownership. Keep generations fresh on reuse.

| Observation | Raw handle | Generation | Live |
| --- | --- | --- | --- |
| Acquired | h | 7 | true |
| Closed | h | 7 | false |
| Reused | h | 8 | true |

For this trace, `retire(acquired, closed)` and `reuse(closed, reused)`
give `!same_instance(acquired, reused)` via `stale_after_reuse`. Distinct
duplicate handles can refer to the same object. Closing one slot need not
destroy the object.

- `kernel_close` and `socket_close` describe separate successful retirement
  events for [CloseHandle](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle)
  and [closesocket](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-closesocket).
  The caller must establish that the resource kind and close operation match.
- `process_pair` relates the process and initial thread handles returned in
  [PROCESS_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-process_information)
  to two live slots. The model makes no claim that either is still running.
- `shutdown_stream` tracks local send and receive permissions for a connected
  stream after successful [shutdown](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-shutdown).
  Closing a direction cannot re-enable another. Outstanding completion
  notifications have a separate lifetime.
- `ready_to_submit` checks the slot and exclusive permission for
  [OVERLAPPED](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-overlapped)
  storage. Keep that storage and the separate data buffer reserved until
  completion. Use `transfer_completed` only after independently establishing
  success and correlating the packet to its submission. A pointer match alone
  cannot establish the generation.
- `com_add_ref` and `com_release` track local credits for one interface.
  Releasing the last local credit retires that entry. This says nothing
  about object destruction or the global [IUnknown reference count](https://learn.microsoft.com/en-us/windows/win32/api/unknwn/nf-unknwn-iunknown-release).

The [proof job](../.github/workflows/proofs.yml) checks consequences of
these relations, including the transitions below. A client must still
connect its history to actual OS events. Neither successful translation
nor a proof about a transition executes the Windows operation.

### Kernel objects, grants and aliases

[handles::Entry](../specs/src/models/resource/handles.rs) records an
object identity separately from a process-local handle lifetime. The
process identity must distinguish successive incarnations of the same
PID. Assume a consistent history of real, duplicable kernel handles,
exclusive control of the affected entries during each step, the necessary
rights on both processes and an observed output. Caller-supplied object
identities must stay fresh across destruction and recreation.

| Transition | Exact consequences in this domain |
| --- | --- |
| `set_attributes` | [SetHandleInformation](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-sethandleinformation) preserves each unmasked flag, the object, slot and granted access. The protected state rules out a successful `close` |
| `source_disposition` | For a valid, processed, closable source, `DUPLICATE_CLOSE_SOURCE` retires the source even on duplication failure. Otherwise it survives unchanged |
| `duplicate` | [DuplicateHandle](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-duplicatehandle) preserves object identity. The target belongs to the target process and gets the requested inheritance setting. `DUPLICATE_SAME_ACCESS` preserves the granted mask |
| `close` | A successful close retires just this slot. Access through other aliases and the underlying object's lifetime require separate evidence |

For example, duplicating handle **h** of process **P** into **Q** can
produce **h** in **Q** even while **P** retains its handle. Within **P**,
the same numeric result requires retirement and a strictly newer generation.
`duplicate_has_distinct_lifetime` proves that both cases produce distinct
lifetimes. Check freshness against earlier entries in the target table, too.
No particular numeric result or allocation strategy is assumed.

The [SDK declarations](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/handleapi.h#L34-L53)
mark invalidation on close and an output pointer for duplication. A
[ReactOS Wine test](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/process.c#L2487-L2548)
expects immediate reuse on ordinary files and continued access to a
protected source. It skips this function on ReactOS x64. Exclude
close-source requests on protected handles, pseudo handles, unobserved
outputs and undocumented options from this model. The
[file access matrix](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/file.c#L5229-L5249)
also motivates leaving the actual granted access to object-specific review
when the same-access flag is absent.

### Overlapped read and write reservations

[overlapped::Request](../specs/src/models/resource/overlapped.rs)
tracks the original submission, direction, data reservation and cancellation
request. The owner is a snapshot at issue time. The ledger covers the
following steps for an accepted transfer on a present Rust slice.

1. `reserve` matches two exclusive permissions and checks the requested
   byte count against the exact slice length and `u32::MAX`. Keep both
   allocations stable, distinct and unavailable to the client. The
   [ReadFile SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/fileapi.h#L993-L999)
   separates output capacity from the transferred count. The
   [WriteFile SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/fileapi.h#L1155-L1161)
   specifies input bytes. Follow the lifetime requirements for
   [reads](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readfile)
   and [writes](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-writefile)
   beyond the Rust call. Establish synchronously rejected submissions separately.
2. `cancel` records a successful targeted
   [CancelIoEx](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex).
   The [optional pointer](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/ioapiset.h#L117-L120)
   must identify this operation for this rule. The null, handle-wide
   form requires reasoning about all outstanding operations. Neither a
   request nor `ERROR_NOT_FOUND` authorizes reuse.
3. `completed` requires independent terminal evidence for this generation.
   Normalize the observed result to success, `ERROR_OPERATION_ABORTED` or
   another terminal error. Exclude incomplete polls and pending returns.
   [GetOverlappedResult](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-getoverlappedresult)
   has operation-specific count semantics. A successful
   [dequeue](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-getqueuedcompletionstatusex)
   can include failed transfers. Check the individual result and port before
   using `successful_packet`, which also checks the key, pointer and bound.
   Drain or separately correlate any outstanding notifications before reuse.

`cancel_holds_both_reservations` and `completed_once` exclude early and
double retirement. `packet_within_request` handles a successful transfer
winning the cancellation race. No error implies a pristine buffer or zero
side effects. The [ReactOS pipe cases](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/kernel32/pipe.c#L3085-L3122)
include selective cancellation, a second request missing the operation
and consumption of part of a write before cancellation.

### COM identity and credit accounting

[com::Reference](../specs/src/models/resource/com.rs) pairs the canonical
`IUnknown` identity with a local credit account for an erased interface
pointer. Work in a single COM context with a conforming implementation.
Each live returned pointer must have one consistent local account.
`query` creates a one-credit account on first acquisition or adds one
credit to the existing account. If the returned pointer equals the source
pointer, the previous account must be the source account.
`query_of_same_pointer_balances` proves that one subsequent release
restores the original local balance.

The [SDK output annotation](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/Unknwn.h#L121-L127)
identifies a COM interface output. The
[QueryInterface rules](https://learn.microsoft.com/en-us/windows/win32/api/unknwn/nf-unknwn-iunknown-queryinterface%28refiid_void%29)
justify `query_unknown` and `queries_agree_on_identity` for `IID_IUnknown`.
Other IIDs can return distinct pointers. The
[ReactOS test double](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ole32/compobj.c#L1083-L1106)
exercises shared and distinct pointers, clears unsupported output and
calls AddRef on success. Its fixed AddRef return illustrates why
[local credits](https://learn.microsoft.com/en-us/windows/win32/com/rules-for-managing-reference-counts)
must be tracked independently of the reported count.

These additional header and ReactOS links document manual source review.
They supplement the [SAL](sal.md) and [ReactOS](reactos.md) indexes.
The cited test cases were read as examples. The proof job does not run them.

## Thread-local apartment balance

The [apartment relations](../specs/src/models/resource/com.rs) track one
thread lifetime, its active mode and its explicit initialization depth.
For a complete isolated history, `S_OK` starts the balance and `S_FALSE`
adds another credit in the same mode. Either success requires a matching
`CoUninitialize`. Failure leaves the previous depth intact. A conflicting
request cannot change the mode. See [CoInitializeEx](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex)
and the [repeat-initialization observations](reactos.md).

The mode argument abstracts the apartment bit only. The caller checks
reserved arguments and other flags at the API boundary. Do not apply
this history across implicit MTA use, a neutral-apartment transition,
initialization spies or callbacks that reenter COM. The two lemmas prove
the repeated-initialization balance and the effect of a mode conflict.

The same feature provides [file sharing and allocation](extended-io.md)
and [waitable resource transitions](synchronization.md). Use
`winrt-stream-models` for [WinRT buffer and reader state](streams.md).
