# Reviewing SDK annotation candidates

[metadata/sal.json](../metadata/sal.json) records seven Win32 declarations
from the [pinned SDK snapshot](https://github.com/microsoft/win32metadata/tree/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um).
The records describe the C declarations. They are outside the Rust build,
Creusot specifications and native property checks. No review candidate becomes
an assumption automatically.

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

The following tests use synthetic declarations and the checked-in JSON. They
work without an SDK checkout and check the extractor and report format. The
command above separately checks the actual SDK content.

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
