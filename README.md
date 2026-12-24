# windows-creusot

Verify code that calls Microsoft's `windows` crate directly. The
[specification crate](specs) supplies external Creusot contracts. Existing
binding types, signatures and call sites stay unchanged. No wrappers,
assertions or resource tracking run in your application.

The [coverage ledger](docs/coverage.md) tracks **463 Windows functions**
and **5,352 Rust methods** for `windows = 0.101.0` and Creusot 0.16.0.
The [namespace table](docs/sdk-coverage.md) includes every Win32 module in
that projection, including the ones with no contracts. Of the 463 functions,
73 have generated `wincheck` campaigns and 34 have separate OLE Automation
tests. The other 356 are verification assumptions without native tests.

| Component | Used by | Purpose |
| --- | --- | --- |
| [windows-creusot](specs) | Verification builds | Native `extern_spec!` declarations and T1–T4 models |
| [windows-creusot-test](runner) | Developers and CI | Generate the `wincheck` CLI and separate Automation and flag property tests |
| [WinMD checker](tools/winmd) | Maintainers | Compare native metadata against reviewed projected signatures in a separate workspace |

Creusot assumes external contracts when proving callers. The runner uses
the same `requires` and `ensures` to look for counterexamples on Windows.
A passing campaign cannot prove the OS implements a contract or establish
whether preconditions exclude legitimate calls.

## Use from another crate

Keep calling Microsoft’s bindings directly. Enable the matching domain in
your verification build. The spec crate has no default domains. The runner
is a separate development tool and never belongs in the application.

```toml
[features]
verify = ["dep:windows-creusot", "dep:creusot-std"]

[dependencies]
windows = { version = "=0.101.0", features = ["Win32_System_WindowsProgramming"] }
windows-creusot = { git = "https://github.com/WilliamRagstad/windows-creusot", optional = true, features = ["system-windows-programming"] }
creusot-std = { version = "=0.16.0", optional = true }

[dev-dependencies]
creusot-std = "=0.16.0"

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(creusot)"] }
```

```rust
#![cfg_attr(creusot, deny(creusot::contractless_external_function))]
#[cfg(creusot)]
use creusot_std::prelude::*;
#[cfg(creusot)]
use windows_creusot as _;
use windows::Win32::System::WindowsProgramming::MulDiv;

#[cfg_attr(creusot, requires(x@ >= -1000000 && x@ <= 1000000))]
#[cfg_attr(creusot, ensures(result@ == x@))]
pub fn identity(x: i32) -> i32 {
    unsafe { MulDiv(x, 2, 2) }
}
```

Build normally with `cargo build --release` on Windows. The `verify` feature
activates the proof dependencies. For a Linux verification host, install
Creusot 0.16.0 with Why3find and the provers. If your workspace has no
`why3find.json`, copy [the example configuration](tests/consumer/why3find.json)
to its root. Keep the optional dependencies above. The pinned Creusot
initializer would rewrite the `creusot-std` dependency. Use a Windows target
and disable source spans to avoid backslashes in identifiers generated from
Windows standard-library paths.

```sh
rustup target add --toolchain nightly-2026-10-26 x86_64-pc-windows-gnu
cargo +nightly-2026-10-26 creusot --span-mode off -- --target x86_64-pc-windows-gnu --features verify
```

The import loads specifications for the exact upstream Rust items. The lint turns an absent
contract into a diagnostic. Pin the Git dependency to a tested commit in
production. The dev dependency lets the Creusot CLI discover its version
before resolving verification features.

| Spec feature | Scope |
| --- | --- |
| `foundation` | Enable the upstream Foundation types. Select a model or contract group for behavior |
| `globalization` | Encoding and locale functions |
| `system-windows-programming` | Integer arithmetic |
| `networking-winsock` | Host and network byte order conversions |
| `foundation-status`, `security` | NTSTATUS translation and SID sizing |
| `network-management-iphelper` | Legacy interface index |
| `system-threading`, `system-environment`, `system-information`, `storage-filesystem` | Processor groups, system and directory queries |
| `all-contracts` | All 73 [CLI functions](metadata/bindings.json) |
| `proof-foundation`, `proof-text` | [Status, resources and modules](docs/extended-foundation.md), [text conversions and locale queries](docs/extended-text.md) |
| `proof-time`, `proof-geometry` | [Clocks and date formats](docs/extended-time.md), [GDI and regions](docs/extended-geometry.md) |
| `proof-memory`, `proof-storage`, `proof-threading`, `proof-io` | [Heaps, files and synchronization](docs/extended-resources.md), [I/O, pipes and console](docs/extended-io.md) |
| `proof-network`, `proof-internet`, `proof-com` | [Winsock and COM](docs/extended-com-network.md), [IP Helper and Internet APIs](docs/extended-internet.md) |
| `all-external` | All 390 [additional functions](metadata/external.json), including the 34 Automation conversions |
| `value-models`, `resource-models`, `all-models` | [T1 and T2 values](docs/value-models.md), [geometry](docs/extended-geometry.md) and [T3 and T4 resources](docs/resource-models.md) |
| `flags-*`, `all-flags` | [33 groups and 854 flag types](docs/flags-consumer.md), six methods per type |
| `handles-*`, `all-handles` | [13 groups and 221 handle types](docs/handles.md), one sentinel test per type |
| `codegen` | Token capture for development tools only |

Features are additive. For example, combine `networking-winsock` and
`flags-networking` for the four byte-order functions and socket flag methods.
Use `value-models` for expressions such as
`windows_creusot::models::value::succeeded(hr)`. The models are visible
under `cfg(creusot)` on Windows targets. Combine `all-contracts` and
`all-external` for the whole free-function catalog. Prefer narrow domain
features in applications. Enabling every flag and handle group in the same
build loads much of the SDK and can exhaust compiler memory.

The [standalone consumer](tests/consumer) checks direct calls, including
[buffer queries and byte-order round trips](tests/consumer/src/surface.rs).
The [erasure check](scripts/check-erasure.sh) compares optimized Windows x64
GNU code and relocations with and without the proof dependency. The
[downstream check](scripts/check-consumer.sh) also removes the import and
dependency in turn and expects Creusot to reject each case.

## Write a contract

Use one namespace per file under [Win32](specs/src/windows/Win32) and list
it once in [the catalog](specs/src/lib.rs). The local `win32_spec!` helper
expands the dotted path to native nested modules inside `extern_spec!`.

```rust
win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        /// Signed scaling with nearest-integer rounding. A return of -1 is ambiguous.
        #[ensures(denominator@ == 0 ==> result@ == -1)]
        #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
        #[ensures(number@ >= -1000000 && number@ <= 1000000
            && numerator@ >= 1 && numerator@ <= 65535
            && denominator@ == numerator@ ==> result@ == number@)]
        // Bound the residual by half a unit without signed integer division.
        #[ensures(denominator@ > 0 && result@ != -1 ==>
            2 * (number@ * numerator@ - result@ * denominator@) <= denominator@
            && 2 * (result@ * denominator@ - number@ * numerator@) <= denominator@)]
        #[ensures(denominator@ < 0 && result@ != -1 ==>
            2 * (number@ * numerator@ - result@ * denominator@) <= 0 - denominator@
            && 2 * (result@ * denominator@ - number@ * numerator@) <= 0 - denominator@)]
        // Whole-unit overflow on either side. Leave the half-unit boundaries open.
        #[ensures(denominator@ > 0 && (number@ * numerator@ >= 2147483648 * denominator@
            || number@ * numerator@ <= -2147483649 * denominator@) ==> result@ == -1)]
        #[ensures(denominator@ < 0 && (number@ * numerator@ <= 2147483648 * denominator@
            || number@ * numerator@ >= -2147483649 * denominator@) ==> result@ == -1)]
        unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    }
}
```

All inputs to this declaration are permitted. The runner samples both
the full domain and feasible input guards from implications. For the
identity case it draws one positive factor for both multiplier and divisor
and shrinks them together. A guard guides sampling without adding a caller
obligation. Add declarations inside a block under the same module path
as the binding. Supported changes take effect on the next Cargo build.

Use [the external modules](specs/src/external/mod.rs) for additional
contracts, including stateful functions and generic parameters.
`python3 scripts/check-external.py --consumer` checks the attached clauses
from a fresh consumer across both catalogs. The inventory tool runs independently of the library build.

## Run locally

Use stable Rust and Python 3.11+. With a populated Cargo cache, the workspace tests run offline.

```sh
cargo fetch --locked
cargo test --locked --offline --workspace --features automation-tests
python3 scripts/check-flags.py
python3 scripts/check-handles.py
python3 scripts/check-external.py
python3 scripts/check-coverage.py
python3 scripts/check-bindings.py --inventory --runner
python3 -B -m unittest discover -s scripts -p 'test_*.py'
cargo run --locked --release -p windows-creusot-test -- --list
cargo run --locked --release -p windows-creusot-test -- --dry-run --cases 10000 --seed 42
```

On Linux and macOS, the generated tests exercise input selection. Portable
compiler tests also inject artificial observations to check the monitor and
shrinker. A dry run always reports `inputs-only` and zero native calls, even
on Windows. There is no emulated Windows backend.

### Check the Creusot expansion and run the proofs

With Creusot 0.16.0 and the Windows GNU target installed for its pinned
nightly, run the translation step on a Linux host.

```sh
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --target x86_64-pc-windows-gnu --locked --features all-contracts,all-models,all-external
```

The explicit target activates the Windows declarations. This exercises the
real Creusot macro and generates verification metadata. It does not run
Why3 or prove the behavior of the Windows implementation.

With a full Creusot installation including Why3find and the provers,
run `bash scripts/prove.sh`. The [proof workflow](.github/workflows/proofs.yml)
checks downstream Rust functions and 18 model lemmas. Separately,
`python3 scripts/check-flags-consumer.py` inspects every imported flag
method's postcondition in the generated Coma. The corresponding handle
check is `python3 scripts/check-handles.py --consumer`. See [the verification
checklist](docs/coverage.md#how-to-verify-a-change) for the other checks.

## Run on a Windows VM

Download the artifact for your Windows version from
[Windows conformance](https://github.com/WilliamRagstad/windows-creusot/actions/workflows/windows.yml)
and run its `wincheck.exe` in PowerShell. A prebuilt binary needs neither
Rust nor Creusot. To build from source with the Windows MSVC toolchain, run
`cargo build --locked --release -p windows-creusot-test`. The executable is
under `target\release`.

```powershell
.\wincheck.exe --cases 10000 --seed 42 --out run.json
.\wincheck.exe --api MultiByteToWideChar --seed 123 --cases 1000
.\wincheck.exe --shard 1/2 --seed 42 --cases 1000
.\wincheck.exe --replay examples\query.json
```

Use `--list` to see fully qualified Rust paths. Short names work when
unambiguous. `--shard N/M` assigns each complete path to one deterministic
partition numbered 1 through M. Use this with `--list` to plan jobs.
A run of an empty partition is an error.

Use a new filename with `--out`. Omitting it prints JSON to stdout. Exit code
0 means the requested run completed without a disagreement, 1 means a failed
postcondition and 2 means the runner could not complete the request.
The first disagreement stops the suite. Proptest shrinks the case while
preserving the first failing clause. Replay a failing report with
`wincheck.exe --replay run.json`. Replay checks the current preconditions
and allocation budget again. Keep the executable and report together when
comparing releases.

A [single input](examples/query.json) names the API and its arguments.

```json
{"api":"MultiByteToWideChar","input":{"page":65001,"flags":8,"src":[97],"dst":null}}
```

An output argument is a capacity in UTF-16 code units. JSON `null` means
an absent destination and `0` means a present empty slice. The runner allocates
distinct initialized storage for each output. No pointer comes from JSON.
The input format and report schema changed in 0.2. Use the matching executable
for older reports. Examples are optional replay inputs and never run as
additional test cases in the property campaign.

### Windows versions and evidence

[CI](.github/workflows/windows.yml) runs the same seed and 10,000 cases per
API on Windows Server 2022 and 2025 x64. The jobs use `--expect-build 20348`
and `--expect-build 26100` respectively. A host mismatch is an error before
any API checks. Use the same switch to pin a VM, or omit it to record another
supported system. Each job uploads its executable and report separately.
CI [compares each report](scripts/check-report.py) with the full reviewed
clause list and requires every postcondition to be exercised.

Run the [Automation checks](docs/extended-com-network.md) with
`cargo test --locked -p windows-creusot-test --features automation-tests --test automation`.
On a Windows development machine,
`python scripts/test-flags.py`
also runs [generated flag tests](docs/flags-consumer.md) with shrinking,
including pre-state and final-state checks for assignment. They run in a
separate test binary and add no assertions to applications or `wincheck.exe`.

Each report includes the detected Windows version, build, revision, server
flag, architecture, seed, API path, signature and predicates. `coverage[i]` corresponds to
`ensures[i]`. A false top-level implication guard is counted as inactive.
Check these counts before interpreting a pass. Shrink calls are reported
separately. A passing run on a server image does not establish client
compatibility or behavior across all Windows revisions.

## What gets compiled

1. For a Windows target, [the spec crate](specs/src/lib.rs) includes
   the selected namespace files with Creusot's `extern_spec!` in scope. Creusot attaches
   the specifications to the external bindings. Ordinary Cargo builds erase
   the macro. Run `cargo check --locked -p windows-creusot --no-default-features`
   on Windows to check the standalone crate.
2. The runner enables the optional `codegen` feature on its build and test
   dependencies. Inside `windows_creusot::declarations()`, a locally scoped
   macro captures the same enabled blocks as tokens. This works on a
   non-Windows build host and leaves the Windows expansion intact. Cargo
   tracks the included file. [build.rs](runner/build.rs) passes the tokens
   directly to the [compiler](runner/codegen/mod.rs), which uses Syn for
   modules and signatures and Creusot's [pearlite-syn](https://docs.rs/pearlite-syn/)
   for each `requires` and `ensures` expression.
3. [Interval inference](runner/codegen/bounds.rs) intersects scalar and length
   constraints from `requires`. Equality produces a constant strategy, for
   example `page@ == 65001` yields `Just(65001u32)`. The generic
   [strategies](runner/src/strategies.rs) draw slices within a 256-element
   budget. Equal scalar parameters share a single draw and shrink together.
   Byte generators include ASCII, multibyte UTF-8 and unrestricted byte sequences.
   An absent output is possible only when the interval admits zero.
4. The complete generated predicate filters candidates, including shrinks.
   Bounds that have no feasible values fail the build. Residual constraints
   can exhaust Proptest's rejection budget, which fails the run.
5. The compiler emits typed inputs, native calls, guarded checks, test
   functions and CLI registrations into Cargo's `OUT_DIR/suite.rs`. The
   [runtime](runner/src/runtime.rs) evaluates the generated checks in release
   builds as well as tests. Input guards in `ensures` can bias sampling. Only `requires` limits admissible calls.

For free functions the [executable subset](runner/codegen/expr.rs) covers boolean operations,
implication, comparisons, bounded integer arithmetic, integer views, flag and NTSTATUS words, byte and UTF-16 slice lengths
and the exact optional slice capacity match used by the declarations.
Only lengths of borrowed buffers are observed. Integer projections, constants
and intermediate computations must fit in `i128`. Division and remainder
require a nonnegative dividend and a positive literal divisor. The free
function compiler does not support quantifiers, ghost state, arbitrary
functions, prophetic values or general pattern matching. The flag compiler
supports final values specifically for the two assignment methods.
An unsupported clause stops generation. Testing a new unsafe API requires
reviewing its path and signature in `reviewed` before allowing native calls.
Adding a property within the subset requires only a spec edit.

## Selected executable contracts

| Binding | Domain | Checked results |
| --- | --- | --- |
| [MultiByteToWideChar](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar) | Explicit nonempty byte slice, CP_UTF8, MB_ERR_INVALID_CHARS | Nonnegative count, positive capacity bounds the result, successful count fits the input byte length |
| [LCIDToLocaleName](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcidtolocalename) | LOCALE_USER_DEFAULT, zero flags | Nonnegative count bounded by LOCALE_NAME_MAX_LENGTH and by positive capacity |
| [MulDiv](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-muldiv) | All `i32` triples | Zero divisor returns −1, zero multiplier with positive divisor returns zero, exact bounded identity, signed rounding residual and sufficient overflow conditions |
| [htons](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htons) and [ntohs](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohs) | All `u16` | Exact two-byte reversal |
| [htonl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htonl) and [ntohl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohl) | All `u32` | Exact four-byte reversal |

The [complete executable inventory](metadata/clauses.json) includes the
Unicode classification and casing guards, locale and directory bounds,
processor counts, SID sizing and status mappings. The two buffer contracts
in the table permit zero on failure. They say nothing about last-error
codes, buffer contents or exactly which inputs must succeed. In particular,
a binding that always returned zero would satisfy the buffer clauses and fail the identity test on nonzero inputs. Stronger
claims belong in the specifications and may require extending the executable
subset. Running a Creusot proof for a downstream caller is a separate step.

The [binding inventory](docs/bindings.md) tracks paths, features and signatures
for every native call. The [SAL extractor](docs/sal.md) records review candidates
from pinned SDK headers. The [WinMD audit](docs/winmd.md) checks native
parameter metadata. The [ReactOS index](docs/reactos.md) separates direct
cases from indirect evidence. The [synthetic capacity check](docs/scale.md) checks
cross-crate transport independently of real Windows coverage.

The first contract draws on the
[SDK SAL declaration](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/stringapiset.h#L118-L130),
[ReactOS tests](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/apitests/kernel32/MultiByteToWideChar.c#L41-L52)
and Microsoft Learn. They inform the specification without adding independent
assertions to the runner. [theory.toml](theory.toml) selects just the contract
source. Building, testing and running CI never submits it to an index.

Implementation references include the
[Creusot external spec macro](https://doc.creusot.rs/creusot_std/macros/macro.extern_spec.html),
[ordinary Cargo expansion](https://github.com/creusot-rs/creusot/blob/v0.16.0/creusot-std-proc/src/dummy.rs#L101-L103),
[Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
and [Proptest strategies](https://docs.rs/proptest/latest/proptest/strategy/trait.Strategy.html).
