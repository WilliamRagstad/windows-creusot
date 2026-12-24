# windows-creusot

Write Win32 contracts once in Creusot and exercise them against Windows.
The workspace contains two crates.

| Crate | Responsibility |
| --- | --- |
| [windows-creusot](specs) | Owns the [external specifications](specs/src/windows/Win32) for Microsoft's Rust `windows` bindings |
| [windows-creusot-test](runner) | Generates a property test per executable free function and the `wincheck` CLI suite at build time |

The runner’s only behavioral predicates are the declared `requires` and `ensures`.
For a generated input x, call Windows only if all preconditions hold. Report
a counterexample if any postcondition is false for the observed return value.
This can falsify an overly strong postcondition. It cannot prove the contract,
detect all missing guarantees or determine whether the preconditions exclude
legitimate callers.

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

Build normally with `cargo build --release`. For verification pass
`--features verify` to Cargo through Creusot. The import loads external
specifications for the exact upstream Rust items. The lint turns an absent
contract into a diagnostic. Pin the Git dependency to a tested commit in
production. The dev dependency lets the Creusot CLI discover its version
before resolving verification features.

| Spec feature | Scope |
| --- | --- |
| `foundation` | Common Windows types |
| `globalization` | Encoding and locale functions |
| `system-windows-programming` | Integer arithmetic |
| `networking-winsock` | Host and network byte order conversions |
| `all-contracts` | All available function domains |
| `value-models` | [T1 and T2 projections, predicates and status methods](docs/value-models.md) |
| `resource-models` | [T3 and T4 memory permissions and resource histories](docs/resource-models.md) |
| `all-models` | Both verification-only model families |
| `codegen` | Token capture for development tools only |

See the [standalone consumer](tests/consumer) and the [roadmap and coverage ledger](docs/coverage.md). In CI the [erasure check](scripts/check-erasure.sh) compares optimized Windows x64 object code and relocations with and without the spec dependency. The [Creusot check](scripts/check-consumer.sh) tests the import, both missing-dependency and missing-import controls, and downstream model use.

## Write a contract

Use one namespace per file under [Win32](specs/src/windows/Win32) and list
it once in [the catalog](specs/src/lib.rs). The local `win32_spec!` helper
expands the dotted path to native nested modules inside `extern_spec!`.

```rust
win32_spec! { mod windows.Win32.System.WindowsProgramming {
    /// A zero divisor and exact scaling cases. Other ratios remain unconstrained.
    #[ensures(denominator@ == 0 ==> result@ == -1)]
    #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
    #[ensures(number@ >= -1000000 && number@ <= 1000000
        && numerator@ >= 1 && numerator@ <= 65535
        && denominator@ == numerator@ ==> result@ == number@)]
    unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
}}
```

All inputs to this declaration are permitted. The runner samples both
the full domain and feasible input guards from implications. For the
identity case it draws one positive factor for both multiplier and divisor
and shrinks them together. A guard guides sampling without adding a caller
obligation. Add declarations inside a block under the same module path
as the binding. Supported changes take effect on the next Cargo build.

## Run locally

Use stable Rust. With a populated Cargo cache, all workspace tests run offline.

```sh
cargo fetch --locked
cargo test --locked --offline --workspace
python3 scripts/check-bindings.py --inventory --runner
python3 -B -m unittest discover -s scripts -p 'test_*.py'
cargo run --locked --release -p windows-creusot-test -- --list
cargo run --locked --release -p windows-creusot-test -- --dry-run --cases 10000 --seed 42
```

On Linux and macOS, the generated tests exercise input selection. Portable
compiler tests also inject artificial observations to check the monitor and
shrinker. A dry run always reports `inputs-only` and zero native calls, even
on Windows. There is no emulated Windows backend.

### Check the Creusot expansion

With Creusot 0.16.0 and the Windows GNU target installed for its pinned
nightly, run the translation step on a Linux host.

```sh
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --target x86_64-pc-windows-gnu --locked --features all-contracts,all-models
```

The explicit target activates the Windows declarations. This exercises the
real Creusot macro and generates verification metadata. It does not run
Why3 or prove the behavior of the Windows implementation.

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

The [executable subset](runner/codegen/expr.rs) covers boolean operations,
implication, comparisons, bounded integer arithmetic, integer views, the flags field, byte slice lengths
and the exact optional slice capacity match used by the declarations.
Only lengths of borrowed buffers are observed. Integer projections and
constants and intermediate computations must fit in `i128`. Division and remainder require a nonnegative dividend and a positive divisor. Quantifiers, ghost state, arbitrary functions,
prophetic values and general pattern matching are currently unsupported.
An unsupported clause stops generation. Testing a new unsafe API requires
reviewing its path and signature in `reviewed` before allowing native calls.
Adding a property within the subset requires only a spec edit.

## Contract scope

| Binding | Domain | Checked results |
| --- | --- | --- |
| [MultiByteToWideChar](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar) | Explicit nonempty byte slice, CP_UTF8, MB_ERR_INVALID_CHARS | Nonnegative count, positive capacity bounds the result, successful count fits the input byte length |
| [LCIDToLocaleName](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcidtolocalename) | LOCALE_USER_DEFAULT, zero flags | Nonnegative count bounded by LOCALE_NAME_MAX_LENGTH and by positive capacity |
| [MulDiv](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-muldiv) | All `i32` triples | Zero divisor returns −1, zero multiplier with positive divisor returns zero, exact identity for numbers in ±1,000,000 and equal factors in 1–65,535 |
| [htons](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htons) and [ntohs](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohs) | All `u16` | Exact two-byte reversal |
| [htonl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htonl) and [ntohl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohl) | All `u32` | Exact four-byte reversal |

The two buffer contracts permit zero on failure. They say nothing about last-error
codes, buffer contents or exactly which inputs must succeed. In particular,
a binding that always returned zero would satisfy the buffer clauses and fail the identity test on nonzero inputs. Stronger
claims belong in the specifications and may require extending the executable
subset. Running a Creusot proof for a downstream caller is a separate step.

The [binding inventory](docs/bindings.md) tracks paths, features and signatures
for every native call. The [SAL extractor](docs/sal.md) records review candidates
from pinned SDK headers. The [synthetic capacity check](docs/scale.md) checks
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
