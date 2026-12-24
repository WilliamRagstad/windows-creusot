# windows-creusot

Write Win32 contracts once in Creusot and exercise them against Windows.
The workspace contains two crates.

| Crate | Responsibility |
| --- | --- |
| [windows-creusot](specs) | Owns the [external specifications](specs/src/contracts.rs) for Microsoft's Rust `windows` bindings |
| [windows-creusot-test](runner) | Generates a property test per declaration and the `wincheck` CLI suite at build time |

The only behavioral predicates are the declared `requires` and `ensures`.
For a generated input x, call Windows only if all preconditions hold. Report
a counterexample if any postcondition is false for the observed return value.
This can falsify an overly strong postcondition. It cannot prove the contract,
detect all missing guarantees or determine whether the preconditions exclude
legitimate callers.

## Write a contract

Edit [specs/src/contracts.rs](specs/src/contracts.rs) directly. It contains a
single native Creusot `extern_spec!` block. Here is the `MulDiv` declaration
in isolation.

```rust
extern_spec! {
    mod windows {
        mod Win32 {
            mod System {
                mod WindowsProgramming {
                    #[requires(number@ >= -1000000 && number@ <= 1000000)]
                    #[requires(numerator@ >= 1 && numerator@ <= 65535)]
                    #[requires(denominator@ == numerator@)]
                    #[ensures(result@ == number@)]
                    unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
                }
            }
        }
    }
}
```

The equality in `requires` makes the generator draw a single positive value
for both factors and shrink them together. The `ensures` clause checks the
Windows result against the original number. Add new declarations inside the
existing block, under the same module path as the Rust binding. Changes to
supported clauses take effect on the next Cargo build.

## Run locally

Use stable Rust. With a populated Cargo cache, all workspace tests run offline.

```sh
cargo fetch --locked
cargo test --locked --offline --workspace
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
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --target x86_64-pc-windows-gnu --locked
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
.\wincheck.exe --replay examples\query.json
```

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
flag, architecture, seed and predicates. `coverage[i]` corresponds to
`ensures[i]`. A false top-level implication guard is counted as inactive.
Check these counts before interpreting a pass. Shrink calls are reported
separately. A passing run on a server image does not establish client
compatibility or behavior across all Windows revisions.

## What gets compiled

1. For a Windows target, [the spec crate](specs/src/lib.rs) includes
   `contracts.rs` with Creusot's `extern_spec!` in scope. Creusot attaches
   the specifications to the external bindings. Ordinary Cargo builds erase
   the macro. Run `cargo check --locked -p windows-creusot --no-default-features`
   on Windows to check the standalone crate.
2. The runner enables the optional `codegen` feature on its build and test
   dependencies. Inside `windows_creusot::declarations()`, a function-local
   macro captures the body of the same block as tokens. This works on a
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
   builds as well as tests. Changing `ensures` never narrows the generator.

The [executable subset](runner/codegen/expr.rs) covers boolean operations,
implication, comparisons, integer views, the flags field, byte slice lengths
and the exact optional slice capacity match used by the declarations.
Only lengths of borrowed buffers are observed. Integer projections and
constants must fit in `i128`. Quantifiers, ghost state, arbitrary functions,
prophetic values and general pattern matching are currently unsupported.
An unsupported clause stops generation. Testing a new unsafe API requires
reviewing its path and signature in `reviewed` before allowing native calls.
Adding a property within the subset requires only a spec edit.

## Contract scope

| Binding | Domain | Checked results |
| --- | --- | --- |
| [MultiByteToWideChar](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar) | Explicit nonempty byte slice, CP_UTF8, MB_ERR_INVALID_CHARS | Nonnegative count, positive capacity bounds the result, successful count fits the input byte length |
| [LCIDToLocaleName](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcidtolocalename) | LOCALE_USER_DEFAULT, zero flags | Nonnegative count bounded by LOCALE_NAME_MAX_LENGTH and by positive capacity |
| [MulDiv](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-muldiv) | Signed input between −1,000,000 and 1,000,000, equal multiplier and divisor in 1–65,535 | Exact identity, including negative values |

The two buffer contracts permit zero on failure. They say nothing about last-error
codes, buffer contents or exactly which inputs must succeed. In particular,
a binding that always returned zero would satisfy the buffer clauses and fail the identity test on nonzero inputs. Stronger
claims belong in the specifications and may require extending the executable
subset. Running a Creusot proof for a downstream caller is a separate step.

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
