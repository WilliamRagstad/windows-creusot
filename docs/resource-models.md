# Memory and resource models

Enable `resource-models` on `windows-creusot` in the verification build. The
[resource module](../specs/src/models/resource.rs) is available under
`windows_creusot::models::resource` on Windows with `cfg(creusot)`. The models
are logical predicates that a client can use to describe an operation. Their
definitions add no Win32 calls, runtime tracking, automatic ownership claims
or new trusted axioms.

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

The four lemmas generate Creusot proof obligations. Translation tests check
that Creusot accepts the models. Proving those obligations and connecting a
client's history to actual OS events are separate verification tasks.
