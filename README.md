# windows-creusot

Verify code that calls Microsoft's `windows` crate directly. The
[specification crate](specs) supplies external Creusot contracts. Existing
binding types, signatures and call sites stay unchanged. No wrappers,
assertions or resource tracking run in your application.

The [coverage ledger](docs/coverage.md) tracks **6,636 contracts** for
`windows = 0.101.0` and Creusot 0.16.0. These cover 486 Win32 free functions,
two WDK free functions and 6,148 methods and associated functions. The
[testability ledger](docs/testability.md) explains the split among free
functions. The generator selects 73 for `wincheck`, 55 for separate OLE
Automation tests and 360 for verification only.

[Explore beyond Win32](docs/beyond-win32.md) for Windows Runtime (WinRT)
and Windows Driver Kit (WDK) coverage and the next opportunities. The
[projection inventory](docs/windows-inventory.md) surveys all 671 upstream
modules. The [Win32 namespace table](docs/sdk-coverage.md) shows where
contracts already exist.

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

#[cfg_attr(creusot, requires(x@ > i32::MIN@))]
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
| `foundation` | Enable the upstream Win32 Foundation types. Select a model or contract group for behavior |
| `globalization` | Encoding and locale functions |
| `system-windows-programming` | Integer arithmetic |
| `networking-winsock` | Host and network byte order conversions |
| `foundation-status`, `security` | NTSTATUS translation and SID sizing |
| `network-management-iphelper` | Legacy interface index |
| `system-threading`, `system-environment`, `system-information`, `storage-filesystem` | Processor groups, system and directory queries |
| `wdk-bit-scan` | [Least and most significant set bit](specs/src/windows/Wdk/System/SystemServices/bit_scan.rs), verification only |
| `all-contracts` | All 488 [Win32 and WDK free functions](metadata/contracts.json) |
| `proof-foundation`, `proof-text` | [Status, resources and modules](docs/extended-foundation.md), [text conversions and locale queries](docs/extended-text.md) |
| `proof-time`, `proof-geometry` | [Clocks and date formats](docs/extended-time.md), [GDI and regions](docs/extended-geometry.md) |
| `proof-memory`, `proof-storage`, `proof-threading`, `proof-io` | [Heaps, files and synchronization](docs/extended-resources.md), [I/O, pipes and console](docs/extended-io.md) |
| `proof-network`, `proof-internet`, `proof-com` | [Winsock and COM](docs/extended-com-network.md), [IP Helper and Internet APIs](docs/extended-internet.md) |
| `all-external` | Compatibility group enabling the `proof-*` features and their dependencies |
| `value-models`, `resource-models`, `all-models` | [T1 and T2 values](docs/value-models.md), [geometry](docs/extended-geometry.md) and [T3 and T4 resources](docs/resource-models.md) |
| `winrt-stream-models` | [Buffer, DataReader and shared storage](docs/streams.md), included in `all-models` |
| `winrt-foundation`, `winrt-ui`, `all-winrt-helpers` | [GUID equality and empty GUID](specs/src/windows/Foundation/guid_helper.rs), [ARGB color construction](specs/src/windows/UI/color_helper.rs) |
| `flags-*`, `all-flags` | [48 groups and 985 flag types](docs/flags-consumer.md), six methods per type across Win32, WinRT and WDK |
| `handles-*`, `all-handles` | [14 groups and 228 handle types](docs/handles.md), one sentinel test per type across Win32 and WDK |
| `codegen` | Expose structured declarations and model definitions for selected domains |
| `codegen-all` | Inspect all free functions and models without enabling their Windows binding features |

Features are additive. For example, combine `networking-winsock` and
`flags-networking` for the four byte-order functions and socket flag methods.
Use `value-models` for expressions such as
`windows_creusot::models::value::succeeded(hr)`. The models are visible
under `cfg(creusot)` on Windows targets. The `all-contracts` feature now
includes `all-external`. If you previously used `all-contracts` for the
73 CLI functions, you can select their individual domains to keep the
smaller dependency set. Enabling every flag and handle group in the same
build loads much of the SDK and can exhaust compiler memory.

For WinRT, pair the binding's `Foundation` or `UI` feature with
`winrt-foundation` or `winrt-ui` on the spec crate. The
[WinRT consumer](tests/consumer/src/winrt.rs) proves properties of
`GuidHelper::Equals`, `GuidHelper::Empty` and `ColorHelper::FromArgb` on
`Ok`. The contracts leave activation errors unconstrained. These calls
are verification-only. Choose `flags-runtime-storage` for WinRT file
attributes, or `flags-wdk` and `handles-wdk` for the WDK value methods.

The [standalone consumer](tests/consumer) checks direct calls, including
[buffer queries and byte-order round trips](tests/consumer/src/surface.rs).
The [erasure check](scripts/check-erasure.sh) compares optimized Windows x64
GNU code and relocations with and without the proof dependency. The
[downstream check](scripts/check-consumer.sh) also removes the import and
dependency in turn and expects Creusot to reject each case.

## Prove properties across calls

Use the original binding directly. For example, with `proof-com` enabled the
[standalone caller](tests/consumer/src/surface.rs) can tell whether a narrowing
conversion **must succeed** under the [ordinary-operation assumptions](docs/extended-com-network.md)
of the typed scalar model, which exclude resource exhaustion.
The successful value must also be exact.

```rust
#[cfg(creusot)]
use creusot_std::prelude::*;
#[cfg(creusot)]
use windows_creusot as _;

#[cfg_attr(creusot, ensures(match result {
    Ok(y) => y@ == x@,
    Err(_) => x@ < i16::MIN@ || x@ > i16::MAX@,
}))]
pub fn conversion(x: i32) -> windows::core::Result<i16> {
    unsafe { windows::Win32::System::Ole::VarI2FromI4(x) }
}
```

For stateful calls, supply a consistent history in verification code.
`resource-models` includes [handle identity and I/O](docs/resource-models.md),
[allocation and file sharing](docs/extended-io.md) and
[synchronization](docs/synchronization.md). The separate
[WinRT stream model](docs/streams.md) tracks aliases, initialized prefixes
and reader cursors. For example, a successful cancellation request still
leaves both the control record and the data buffer reserved. An observed
completion retires those reservations. A client must establish the actual
events and permissions. These predicates never create ownership or issue calls.
The [independent client](tests/consumer/src/histories.rs) composes transitions
to prove when a reused address represents a new operation, which nested unlock
revokes access, and how an uncontended wait and release restore a semaphore.

## Write a contract

Follow the original binding namespace under [windows](specs/src/windows).
A WinRT static method uses a native `extern_spec!` block with an `impl`
for its declaring type. For Win32 and WDK free functions, use the dotted helper.
For example, [arithmetic.rs](specs/src/windows/Win32/System/WindowsProgramming/arithmetic.rs)
contains the full declaration for `windows::Win32::System::WindowsProgramming`.
Use one `win32_spec!` block per free-function file. The helper expands the dotted path to
native nested modules inside `extern_spec!`.

```rust
win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        #[ensures(denominator@ == 0 ==> result@ == -1)]
        #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
        #[ensures(number@ > i32::MIN@ && numerator@ > 0 && denominator@ == numerator@
            ==> result@ == number@)]
        // Further rounding and overflow clauses omitted here.
        unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    }
}
```

This excerpt shows three of the seven postconditions. All inputs to this declaration are permitted. The runner samples both
the full domain and feasible input guards from implications. For the
identity case it draws one positive factor for both multiplier and divisor
and shrinks them together. A guard guides sampling without adding a caller
obligation.

Prefer the SDK name for a semantic value, such as `WAIT_FAILED.0@` in
[wait results](specs/src/windows/Win32/System/Threading/wait.rs). For a
type limit, use a projection such as `u32::MAX@`. In the overflow guards
in the [full declaration](specs/src/windows/Win32/System/WindowsProgramming/arithmetic.rs), the projection precedes arithmetic on mathematical integers.
For portable tests, use [fully qualified SDK projections](docs/bindings.md#named-constants).

Register each new free-function file once in [the catalog](specs/src/catalog.rs), in a
scope with the required Cargo feature and Rust imports. Keep generic and
stateful functions in their original namespaces too. A single file can
contain functions with different testability. Cargo tracks changes to
the included declarations.

## How the generator decides what to test

The [test compiler](runner/codegen/mod.rs) classifies each function from
its qualified binding, signature and Pearlite clauses. The source path and
Cargo feature determine where the declaration lives and when it is loaded.
Neither selects a test backend. For example, in `Win32::Security`,
[GetSidLengthRequired](specs/src/windows/Win32/Security/sid.rs) takes a
bounded byte that `wincheck` can generate. [GetLengthSid](specs/src/windows/Win32/Security/sid_length.rs)
needs a live SID. The generator lacks a `PSID` input adapter, so this call
stays verification-only.

| Status | Native checks generated |
| --- | --- |
| `executable` | A reviewed adapter can enforce every precondition and check every postcondition |
| `partial` | The adapter can enforce every precondition and check some postconditions. The ledger records each skipped clause |
| `verification-only` | No native call. Examples include an unreviewed signature, an unsupported precondition, infeasible input bounds or no executable postcondition |

Creusot always receives the full contract. The [machine-readable decisions](metadata/testability.json)
record the backend, one-based `checked_ensures` indices in source order
and reasons for limitations. Inspect a fresh build with
`cargo run --locked -p windows-creusot-test --example testability`.
Classification records what can run. Check [Windows campaign reports](#windows-versions-and-evidence)
for what ran.

After changing a declaration or adapter, refresh the [inventory](docs/bindings.md)
and [coverage ledger](docs/testability.md). Review the generated diff, especially
changes to executable clauses. Run the same commands without `--write` to
check for drift.

```sh
python3 scripts/check-external.py --write
python3 scripts/check-constants.py --write
python3 scripts/check-coverage.py --write
python3 scripts/check-bindings.py --write --runner
```

## Run locally

Use stable Rust and Python 3.11+. With a populated Cargo cache, the workspace tests run offline.

```sh
cargo fetch --locked
cargo test --locked --offline --workspace --features automation-tests
python3 scripts/survey-windows.py
python3 scripts/check-flags.py
python3 scripts/check-handles.py
python3 scripts/check-external.py
python3 scripts/check-constants.py
python3 scripts/check-evidence.py
python3 scripts/survey-windows.py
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
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --target x86_64-pc-windows-gnu --locked --features all-contracts,all-models,all-winrt-helpers
```

The explicit target activates the Windows declarations. This exercises the
real Creusot macro and generates verification metadata. It does not run
Why3 or prove the behavior of the Windows implementation.
Run `python3 scripts/check-external.py --consumer` to check attachment of
all clauses from a fresh consumer for every free function.

With a full Creusot installation including Why3find and the provers,
run `bash scripts/prove.sh`. The [proof workflow](.github/workflows/proofs.yml)
checks 25 downstream Rust functions and 46 model lemmas. Separately,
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

Replay JSON uses numeric values. Here the page is `CP_UTF8` and the flag
word is `MB_ERR_INVALID_CHARS.0`. An output argument is a capacity in
UTF-16 code units. JSON `null` means an absent destination and `0` means
a present empty slice. The runner allocates distinct initialized storage
for each output. No pointer comes from JSON.
The input format and report schema changed in 0.2. Use the matching executable
for older reports. Examples are optional replay inputs and never run as
additional test cases in the property campaign.

### Windows versions and evidence

[CI](.github/workflows/windows.yml) runs the same seed and 10,000 cases per
`wincheck` API on Windows Server 2022 and 2025 x64. The jobs use `--expect-build 20348`
and `--expect-build 26100` respectively. A host mismatch is an error before
any API checks. Use the same switch to pin a VM, or omit it to record another
supported system. Each job uploads its executable and report separately.
CI [compares each report](scripts/check-report.py) with the reviewed
CLI clause list and requires every generated postcondition to be exercised.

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

1. For a Windows target under `cfg(creusot)`, [the spec crate](specs/src/lib.rs)
   includes the selected files with Creusot's `extern_spec!` in scope.
   Creusot attaches the specifications to the original bindings. Ordinary
   builds skip these modules.
2. The runner enables `codegen-all` on its build and test dependencies.
   [Capture](specs/src/capture.rs) takes the namespace and function items
   directly from `win32_spec!` before the verifier constructs nested modules.
   `windows_creusot::sources()` supplies the original signatures, imports,
   feature and file along with `pearlite_syn::Term` preconditions and
   `EnsuresTerm` postconditions. `logic_definitions()` supplies the model
   functions from the same feature groups. With `codegen` alone both APIs
   follow the enabled domains. [build.rs](runner/build.rs) generates the
   [Automation tests](runner/codegen/automation.rs) and the `wincheck`
   suite in one pass. The following steps describe `wincheck`.
3. [Interval inference](runner/codegen/bounds.rs) intersects scalar and length
   constraints from `requires`. The constraint
   `page@ == windows::Win32::Globalization::CP_UTF8@` generates a constant
   strategy using the pinned SDK value of `CP_UTF8`. The generic
   [strategies](runner/src/strategies.rs) draw slices within a 256-element
   budget. Equal scalar parameters share a single draw and shrink together.
   Byte generators include ASCII, multibyte UTF-8 and unrestricted byte sequences.
   An absent output is possible only when the interval admits zero.
4. The complete generated precondition filters candidates, including shrinks.
   If interval inference finds no feasible input, the compiler records the
   reason and omits the native call. Residual constraints can exhaust
   Proptest's rejection budget, which fails the run.
5. The compiler emits typed inputs, native calls, guarded checks, test
   functions and CLI registrations into Cargo's `OUT_DIR/suite.rs`. The
   [runtime](runner/src/runtime.rs) evaluates the generated checks in release
   builds as well as tests. Input guards in `ensures` can bias sampling. Only `requires` limits admissible calls.

### Executable logic

The [expression compiler](runner/codegen/expr.rs) supports boolean operators,
implication, comparisons, integer views, flag and NTSTATUS words, byte and
UTF-16 lengths and bounded arithmetic. Intermediate results must fit in
`i128`. Division and remainder require a nonnegative dividend and a positive
literal divisor. A postcondition can name its result with a simple binder.
Prover triggers do not change the runtime predicate.

When a clause calls an open `#[logic]` function, the [logic compiler](runner/codegen/logic.rs)
resolves its full path and compiles its `pearlite!` body. Within that body
a bare function name resolves in the same model module. Each invocation
binds its own arguments. Supported bodies include local bindings, conditionals,
exhaustive optional-buffer matches, nested calls and indexed sequence views.
For example, changing the delimiter check in [`terminated`](specs/src/models/wide.rs)
changes the generated checks for both locale names and directory paths.
The [compiler tests](runner/tests/compiler.rs) mutate a callee without
changing its callers to check this dependency.

The runner can observe one mutable UTF-16 destination. Its initial view
supplies only capacity. Its final view supplies the actual units after the
call. The runner fills the destination with a nonzero sentinel to expose
missing writes. Out-of-bounds observations fail the entire clause, even
inside negation. Bounded universal checks run over half-open ranges starting
at zero, within the runner's 256-element budget. The [UTF-8 relation](docs/extended-text.md)
has a separate checked witness for its existential quantifiers.

The compiler also generates standalone, seeded Proptest tests from empty
lemma declarations with only `Int` and `bool` inputs and executable clauses.
For [`resource::rebase`](specs/src/models/resource.rs) it draws five integers,
filters them through both calls to `within` in the precondition and checks
the rebased subrange. A separate generated test enumerates all 1,024 tuples
over `{0, 1, 2, −1}` for this lemma, including empty ranges and exact fits.
Each lemma gets at most 4,096 such combinations. The seeded random samples
lie between −32,768 and 32,767, with extra weight on small values.
Run both tests without
Windows using `cargo test --locked -p windows-creusot-test property_crate_models_resource_rebase`.
These samples complement the universal proof.

Ghost resources, recursion, general quantifiers and helper calls with
additional proof obligations remain verification-only. A missing or
unsupported precondition blocks invocation. An unsupported postcondition
is reported with its original index. The runner requires at least one
executable postcondition. The separate flag compiler supports final values
for the two assignment methods.

A parse error stops generation. For valid contracts the ledger reports
the stage that blocks a check. A missing input adapter, for example,
can block a call before the compiler attempts to lower its postconditions.
Before adding a new unsafe call to `wincheck`, review the binding and register its
path and signature in `reviewed`. The Automation adapter separately checks
the OLE namespace and exact scalar conversion signatures.

## Selected executable contracts

| Binding | Domain | Checked results |
| --- | --- | --- |
| [MultiByteToWideChar](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar) | Explicit nonempty byte slice, CP_UTF8, MB_ERR_INVALID_CHARS | Exact null query and write counts, invalid and short-buffer rejection, exact UTF-16 prefix on successful writes |
| [LCIDToLocaleName](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcidtolocalename) | LOCALE_USER_DEFAULT, zero flags | Positive count for queries and sufficient capacity, bounded count and first NUL on successful writes |
| [MulDiv](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-muldiv) | All `i32` triples | Zero divisor returns −1, signed ties round away from zero in the portable range, overflow guards include half units |
| [htons](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htons) and [ntohs](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohs) | All `u16` | Exact two-byte reversal |
| [htonl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-htonl) and [ntohl](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-ntohl) | All `u32` | Exact four-byte reversal |

The [CLI clause inventory](metadata/clauses.json) includes the
Unicode classification and casing guards, locale and directory bounds,
processor counts, SID sizing and status mappings. The runner rejects an always-zero implementation of either text call.
For strict conversion, use `None` to query. A present empty slice can share
the input address, so it admits a failure as well. See the [conditions on
NLS and text outputs](docs/extended-text.md). For scaling, the portable
rounding law excludes `i32::MIN` operands and the asymmetric minimum-result
boundary. [Implementations can diverge](https://list.winehq.org/hyperkitty/list/wine-gitlab%40list.winehq.org/message/UUWLIK66KSTYFTAS4CBINB53JFDPSG6X/)
on the most negative operand. The [mutation tests](runner/src/runtime.rs)
exercise both signs and reject incorrect tie direction and spurious errors.

The [source cross-reference](metadata/native-evidence.csv) maps all 486 Win32
free functions to pinned headers. See [reproduction and limits](docs/sal.md)
when adding another API.

The [binding inventory](docs/bindings.md) tracks paths, features and signatures
for each CLI call. The [SAL extractor](docs/sal.md) records review candidates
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
