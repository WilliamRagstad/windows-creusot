# windows-creusot

Check a Windows API contract against a running system. The first example covers
`MultiByteToWideChar` with strict UTF-8 and explicit byte lengths. The runner
calls Microsoft's Rust binding, records the return value and the relevant
output, and searches for disagreements with the specification.

## Run on a Windows VM

Use a modern x64 Windows VM. Run the prebuilt console executable in PowerShell,
or build it with stable Rust and the Windows MSVC build tools.

```powershell
cargo build --locked --release
.\target\release\wincheck.exe --seed 42 --cases 10000 --out windows.json
.\target\release\wincheck.exe --replay examples\embedded-nul.json
```

With a prebuilt executable in your current directory, use
`.\wincheck.exe --seed 42 --cases 10000 --out windows.json`.
No compiler, Creusot installation, network service or administrator access is
needed at runtime. Output files must be new. Without `--out` the report goes
to stdout. Exit code 0 means no disagreement was observed, 1 means a mismatch
and 2 means the runner could not complete normally.

The runner exercises 51 fixed examples, then 10,000 seeded Proptest cases by
default. It stops at the first discrepancy. For a generated failure, shrinking
retains the original failing property and buffer mode. Replay the saved value
with `wincheck.exe --replay windows.json`. A fixed failure already contains the
concrete input. Success summaries contain the seed and counts. Keep the binary
and lockfile for reproducibility across generator revisions.

Individual replay files contain a UTF-8 string and a capacity in UTF-16 code
units. For example, `{"input":"a","capacity":null}` requests the required count.
Windows can return 1 even though the capacity is zero. Compare with
`{"input":"😀","capacity":1}`, a valid short-buffer call requiring two units.
Replay reports include the observation. The report can contain the supplied
string, so use synthetic data.

## Contract and scope

[The reviewed rule set](tools/generate.py) emits a
[Creusot external specification](specs/src/lib.rs) and
[executable Rust checks](src/generated.rs) from one set of numeric comparisons.
There is no general Pearlite interpreter. Regular Creusot builds erase
`extern_spec!`. The property runner calls ordinary Rust checks explicitly,
including in release builds.

| Rule | When it is checked | Expected behavior |
| --- | --- | --- |
| `count.nonnegative` | Always | Return count is at least zero |
| `write.capacity` | Positive output capacity | Return count fits the destination |
| `utf8.units` | Successful conversion | UTF-16 units do not exceed input bytes |
| `oracle.query` | Null or empty destination | Count agrees with Rust UTF-16 encoding |
| `oracle.short` | Positive insufficient capacity | Zero and ERROR_INSUFFICIENT_BUFFER (122) |
| `oracle.written` | Sufficient capacity | Count matches the expected length |
| `oracle.contents` | Successful write with sufficient capacity | Output prefix matches Rust's UTF-16 sequence |

Only the first three are generated postconditions. The other four independently
test the restricted input domain. A disagreement can be caused by a bad contract,
the adapter, the oracle, or a platform difference. A passing run provides
empirical evidence for that build. It cannot certify the OS or prove an
unbounded contract.

The [adapter](src/native.rs) supplies CP_UTF8 (65001) and MB_ERR_INVALID_CHARS
(8) and uses distinct, live slices. The runner uses 1–256 Unicode scalar values,
up to 1,024 UTF-8 bytes and 0–1,024 output units. It includes embedded NULs,
combining marks, non-BMP characters, both query forms, short buffers, exact fits
and spare capacity. It never generates arbitrary pointers. It reads the thread's
last error only on a zero result. The tail of a buffer and the contents of a
failed write carry no semantic guarantee. All buffers start initialized, so
these tests cannot establish an uninitialized-memory or ownership claim.

The external contract has a wider domain than this sample. In particular,
nonempty byte slices can contain invalid UTF-8 and can be much larger than the
runner's bound. Negative-length C string mode is absent from the Rust slice
projection. The runner records activation and inactivity per clause to expose
vacuous checks. Shrinking calls appear under `reduction`, separate from
`coverage`. The report identifies the rule set, binding, architecture, backend
and OS build. Capture the VM image and patch level alongside it.

## Develop and check the generator

Use stable Rust with rustfmt and Python 3.10 or later. Commit both generated
sources and both lockfiles.

```sh
python3 tools/generate.py --check
cargo test --locked
cargo test --locked --manifest-path specs/Cargo.toml
cargo run --release --locked -- --self-test --cases 10000 --seed 42
```

Remove `--check` to regenerate. The portable self-test uses a scalar-arithmetic
model. It exercises data generation, checking, shrinking and replay without
calling Windows. The tests inject false observations into each check and a
deliberately wrong size-query implementation into the shrinker. The specs tests
parse all clauses using Pearlite 0.16 and check the Rust signature on Windows.
A full Creusot proof of a downstream caller remains separate work.

## Sources and TFE

The scope was derived from [TFE's SAL record](https://theories-for-everything.dotched.chatgpt.site/#/browse?q=lang%3Asal%20name%3AMultiByteToWideChar)
(`src/96e17ba300e13ed9/9053f9c209f0f946`),
[the pinned SDK declaration](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/stringapiset.h#L118-L130),
[Microsoft's documented query and write modes](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar)
and the [ReactOS cases](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/apitests/kernel32/MultiByteToWideChar.c#L41-L52).
The reviewed numeric rules use the documented write semantics and encoding
lengths. The SAL initialization guard alone cannot establish the count bound.
Test expectations never become axioms automatically.

[theory.toml](theory.toml) selects the checked-in specification only. TFE can
index it without building any code. Search a published index with
`repo:WilliamRagstad/windows-creusot lang:creusot name:MultiByteToWideChar`.
Native reports remain separate from the searchable specification.
