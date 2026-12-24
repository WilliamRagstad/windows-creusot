# Reviewing SDK annotation candidates

[metadata/sal.json](../metadata/sal.json) records **143 Win32 declarations**
from the [pinned SDK snapshot](https://github.com/microsoft/win32metadata/tree/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um).
The records describe the C declarations. They are outside the Rust build,
Creusot specifications and native property checks. No review candidate becomes
an assumption automatically.

| Pinned header | Prototypes | Examples |
| --- | ---: | --- |
| `WinBase.h` | 65 | Heap handles, path and profile buffers, resource lookup, processor groups |
| `WinSock2.h` | 43 | Socket operations, byte order, buffer transfer, asynchronous events |
| `WinNls.h` | 29 | Locale, calendar, formatting, geographical names and mapping |
| `stringapiset.h` | 6 | Encoding, ordinal comparison and folding |

The `windows-creusot/sal/2` inventory retains the original seven records.
Every reviewed C name corresponds to one projected function in the
[runner catalog](../metadata/bindings.json) or the
[additional external contracts](../metadata/external.json). The records
are supporting evidence for those functions and add no functions to their
total. The unit test checks this link by name. Signature and clause
attachment checks run separately.

Across the four headers, 61 output buffers have a recognized capacity
(33 UTF-16 and 28 byte buffers). Eighteen input parameters have recognized
read counts. Sixteen prototypes have explicit success guards. Nine output
buffers have initialized-count candidates under a recognized guard.

## Reproduce the report

Use Python 3.10+ and a local checkout of `microsoft/win32metadata` at commit
`d6d7983138d82991cdaf76f855dc0ab3b70bb8a5`. The script reads only four
headers under `generation/WinSDK/RecompiledIdlHeaders/um`. It verifies their
pinned SHA-256 digests after normalizing CRLF to LF and makes no network calls.

```sh
headers=/path/to/win32metadata/generation/WinSDK/RecompiledIdlHeaders/um
python3 scripts/sal-candidates.py --headers "$headers" --check
```

Omit `--check` to rewrite the candidate file. Review the diff before committing.
When updating the SDK pin, inspect each affected prototype, update the digests
and source revision in the script together, then regenerate. Do not copy SDK
headers into this repository.

CI runs the following tests against synthetic declarations and the checked-in
JSON. They check the extractor and report format without an SDK checkout.
Use the command above to check the actual SDK content separately.

```sh
python3 -B -m unittest discover -s scripts -p 'test_sal_candidates.py'
```

## Interpretation

Each record contains a source URL with an inclusive line range, parameter
line numbers and any skipped annotations. `_In_` indicates direction.
`_Success_` supplies a guard for interpreting output annotations. It never
guarantees that a call succeeds.

| Functions | Extracted evidence | Further review required |
| --- | --- | --- |
| `MultiByteToWideChar` | Optional writable UTF-16 capacity. Candidate initialized count on success with a present destination and positive capacity | The C string sentinel and conditional postcondition are listed under `skipped`. Review the projection to Rust slices, encoding behavior and count-query mode separately |
| `LCIDToLocaleName` | Optional writable UTF-16 capacity | This annotation provides no initialized-prefix expression or success condition |
| `MulDiv` | Three signed input parameters | Arithmetic, rounding, overflow and zero-divisor behavior |
| `htons`, `ntohs`, `htonl`, `ntohl` | Input roles and C scalar types | Host endianness and the operation on the input bits |
| `WideCharToMultiByte` | Optional writable byte capacity with a guarded initialized count | Code page, fallback characters and handling of invalid UTF-16 |
| `GetDllDirectoryW`, `GetShortPathNameA` | The explicit success guard puts the returned count strictly below capacity, leaving room for the declared `return + 1` | Error behavior and count-query semantics |
| `sendto`, `recvfrom` | Distinct readable lengths for data and address, or a writable receive capacity | Failure sentinels, pointer-based address lengths and actual bytes transferred |
| `LocalAlloc`, `GlobalAlloc` | Guarded writable byte size | Movable handles, locking, zero-size allocations, ownership and lifetimes |
| `LocalFree`, `GlobalReAlloc` | Release parameter, including whether it is optional | Validity, success, failure and ownership transfer |

### Reading a record

- `capacity_bytes` and `capacity_u16` refer to writable storage in the
  indicated unit. `reads_bytes` and `reads_u16` record the corresponding
  input count parameters. Check sentinel lengths in each API's documentation.
- `initialized_bytes` and `initialized_u16` each pair a count with a guard.
  `declared_count_*` records an expression for which the extractor has no
  adequate guard. For example, an unguarded Winsock `return` could be an
  error. A non-strict capacity guard cannot justify `return + 1`.
- `release_parameters` and `post_writable_bytes` preserve allocation-related
  annotations. Neither creates a Rust permission to access or release memory.
- `skipped` retains annotation names and line numbers. Examples include
  nested NLS conditions, count expressions through pointers, reserved and
  in/out parameters, and result annotations outside the supported subset.

This extractor recognizes only the pinned prototype layout and a small set
of SAL annotations. It skips unrecognized annotations where it can identify
the parameter, and rejects ambiguous or malformed declarations. The C
capacity names refer to explicit length parameters. In the Rust projection
these may be derived from a slice. An optional output annotation alone cannot
establish ownership, aliasing rules, initialization on failure or the meaning
of a zero-length query.

The [ReactOS conversion tests](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/apitests/kernel32/MultiByteToWideChar.c#L41-L52)
are linked as supplementary review material. The extractor does not read
those tests. Compare candidates with official semantics and the pinned Rust
signature before proposing any change to a native specification.

See the separate [native WinMD snapshot](winmd.md) and
[ReactOS evidence index](reactos.md) for complementary checks.
