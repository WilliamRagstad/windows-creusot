# ReactOS evidence

The [advisory index](../metadata/reactos.json) contains 37 observations
from 16 source files at the [pinned ReactOS revision](https://github.com/reactos/reactos/tree/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests).
The sample includes ReactOS API tests and Wine tests carried by ReactOS.
The index records expectations in source code. Its generation executes no C.

The [runner tests](../runner/src/runtime.rs) replay four strict UTF-8 examples
against the generated checks and invoke the binding on Windows. The remaining
entries guide manual review. Neither the verifier nor the deployed test binary
loads this index. Some names identify operations in a resource history with no
separate external specification.

## Interpret the evidence

| Binding | Evidence | Review boundary |
| --- | --- | --- |
| `MultiByteToWideChar` | Four direct strict UTF-8 conversion cases | Two input bytes, including a terminating zero. Null query, adequate capacity, short buffer and invalid encoding |
| `LCIDToLocaleName` | A related default-locale conversion in Wine tests | Uses a resolved locale ID instead of the Rust contract's numeric sentinel. The test includes a ReactOS x64 skip |
| `MulDiv` | Reference calculation in coordinate mapping | The mapping comparison tolerates an error of one. No independent arithmetic assertion |
| `htons`, `ntohs` | Setup and a composed service port check | A service lookup sits between conversions. No isolated byte-order oracle |
| `htonl`, `ntohl` | Loopback conversion in test setup | No assertion about a conversion result |

For the conversion rows, capacity zero means a null-destination query.
The error field `0xBEAF` is a test sentinel and provides no general
last-error guarantee on success. The test harness selects rows by encoded
major and minor versions and uses `0xA00` for ReactOS. These values are
independent of Windows build numbers. Inspect the linked harness lines
before drawing conclusions. A [SAL annotation](sal.md) and a passing test
can both inform review without establishing a universal postcondition.

## Where resource history changes the conclusion

These 27 additional entries identify the API, source lines, selected C
identifiers and a short interpretation. A `state-observation` concerns a
specific sequence. A `boundary-case` tests an edge condition or qualifies
a broader rule. A `test-double` describes the fixture's implementation.

| Model or binding | What the samples distinguish | Scope of the inference |
| --- | --- | --- |
| [Heap allocation](extended-io.md) | Requested bytes, reported size, zeroed growth and diagnostic padding | A successful in-place reallocation keeps its address. No permission to read padding follows |
| Local and global blocks | Fixed addresses, discarded movable blocks, nested locks, [lock-count saturation](extended-io.md) and final unlock | A successful lock at saturation need not grant another credit. Zero from an unlock can indicate the last release. Consult the corresponding last error |
| File opens and mappings | Two-sided share checks, rights requested on duplication and an outstanding view after handle close | Attribute-only opens and section constraints need separate reasoning. Some access checks carry Wine annotations |
| Path and volume buffers | Short or missing storage, a successful terminated path and a volume-name prefix | Legacy short-buffer behavior varies. Prefix checks leave the remaining content open |
| [Handle lifetime](resource-models.md) | Close-and-duplicate can reuse a numeric value. Protecting the source changes the example | The test skips this path on ReactOS x64. Keep generation and object identity separate |
| Overlapped pipe I/O | Cancellation, a repeated cancellation, an aborted completion and a partially consumed write | Cancellation alone releases no buffer reservation and cannot roll back bytes already read |
| [Synchronization](synchronization.md) | Lowest ready event, reset mode, full semaphore and recursive mutex ownership | These are controlled sequences. They establish no scheduling or fairness guarantee |
| COM | Repeated same-mode initialization and a fixture with a constant `AddRef` result | A local credit obligation is independent of the reported global count |
| Winsock | The [SO_OPENTYPE setup](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ws2_32/sock.c#L343-L354) expects a successful round trip using `INVALID_SOCKET`. The [SO_PROTOCOL_INFOA query](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/ws2_32/sock.c#L1612-L1617) expects failure | Account for the option before constraining the result. A sentinel by itself cannot justify a uniform error rule |

## Reproduce offline

Check the committed index against the reviewed entries, with no external
checkout or network access.

```sh
python3 scripts/reactos-evidence.py --check
python3 -B -m unittest discover -s scripts -p 'test_reactos_evidence.py'
```

To additionally validate the upstream sources, use a local ReactOS checkout
at commit `2f40c31e5e7cbee91ebfa69e0c4394455198c664`.

```sh
python3 scripts/reactos-evidence.py --checkout /path/to/reactos --check
```

The [script](../scripts/reactos-evidence.py) validates all 16 LF-normalized
SHA-256 digests, extracts the four selected conversion rows, and verifies
that each other reviewed range contains the relevant call. It also checks
the selected identifiers for resource cases, ignoring comments and diagnostic
strings. These checks locate the evidence. A reviewer still needs to interpret
control flow, platform guards and expected failures.
To change the pin, review the actual test
harness, hashes, ranges and interpretations together. Omit `--check`
with `--checkout` to regenerate the JSON. No third-party test source
needs to be committed.
