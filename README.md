# windows-creusot

Verify code that calls Microsoft's `windows` crate directly. The
[specification crate](specs) supplies external Creusot contracts. Existing
binding types, signatures and call sites stay unchanged. No wrappers,
assertions or resource tracking run in your application.

The [survey](docs/windows-inventory.md) inventories all 671 modules of
`windows = 0.101.0` across Win32, the Windows Runtime (WinRT) and the
Windows Driver Kit (WDK). Creusot 0.16.0 loads the contracts you select.
Every module with a free function or inherent method now has at least one
API contract. The [coverage table](docs/sdk-coverage.md#all-surveyed-namespaces)
separates input checks and result conversions from dedicated specifications.
Many operations still lack a behavioral contract.

| Question | Where to look |
| --- | --- |
| What does this operation guarantee? | [Dedicated contracts](docs/sdk-coverage.md) cover individual APIs and families such as conversions, flag operations, handle checks and WinRT object methods. Inspect their preconditions and assumptions in the [coverage guide](docs/coverage.md). |
| How does the binding shape native results and arguments? | [Projection contracts](docs/projection.md) describe selected error paths, argument bounds, value representations and release methods. The [namespace ledger](metadata/projection.csv) and [unmodeled declarations](metadata/unmodeled.txt) track the remaining gaps. |
| What actually ran on Windows? | The [native runner](docs/native-runner.md) reports observed calls, independent scenarios and gaps per declaration on each tested build. |
| Which calls can wincheck generate? | The [testability ledger](docs/testability.md) explains the CLI and Automation compilers’ decisions. |

The survey counts declarations. A contract may establish just an input
bound or an error-code constraint. [Beyond Win32](docs/beyond-win32.md)
describes the activation, lifetime and driver assumptions that still apply.

| Component | Used by | Purpose |
| --- | --- | --- |
| [windows-creusot](specs) | Verification builds | Native `extern_spec!` declarations and T1–T4 models |
| [windows-creusot-test](runner) | Developers and CI | Generate property tests, exercise Windows resources and report native coverage |
| [WinMD checker](tools/winmd) | Maintainers | Check reviewed CLI imports and export x64 parameter annotations for the projection generator |

Creusot assumes external contracts when proving callers. For supported calls the runner uses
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
| `wdk-bit-scan`, `wdk-services`, `wdk-files`, `wdk-native`, `wdk-kernel`, `wdk-wfp` | [WDK routines and models](docs/wdk-operations.md) for bit indices, bitmaps, SIDs, memory, registry, wait, kernel log offsets, HID and filtering operations. Verification only |
| `desktop-contracts`, `all-contracts` | The smaller consumer set including bit scans, or the complete [dedicated free-function catalog](metadata/contracts.json) |
| `proof-foundation`, `proof-text` | [Status, resources and modules](docs/extended-foundation.md), [text conversions and locale queries](docs/extended-text.md) |
| `proof-time`, `proof-geometry` | [Clocks and date formats](docs/extended-time.md), [GDI and regions](docs/extended-geometry.md) |
| `proof-memory`, `proof-storage`, `proof-threading`, `proof-io` | [Heaps, files and synchronization](docs/extended-resources.md), [I/O, pipes and console](docs/extended-io.md) |
| `proof-network`, `proof-internet`, `proof-com` | [Winsock and COM](docs/extended-com-network.md), [IP Helper and Internet APIs](docs/extended-internet.md) |
| `proof-handles-*`, `proof-handle-results` | [Handle-returning functions](docs/win32-results.md) grouped by devices, graphics, network, security, services, storage, system and UI, or all eight groups |
| `proof-win32-scalar`, `proof-win32-gdiplus`, `proof-win32-icu`, `proof-win32-snmp` | [Scalar behavior](docs/win32-results.md), [GDI+](docs/gdiplus-contracts.md), [ICU](docs/win32-icu.md) and [WinSNMP](docs/win32-snmp.md) |
| `desktop-external`, `all-external` | The original `proof-*` groups or those groups plus the handle-result, scalar, GDI+, ICU and SNMP groups |
| `value-models`, `resource-models`, `all-models` | [T1 and T2 values](docs/value-models.md), [geometry](docs/extended-geometry.md) and [T3 and T4 resources](docs/resource-models.md). The aggregate also includes the two WinRT histories below |
| `winrt-stream-models`, `winrt-async-models` | [Shared buffers and reader cursors](docs/streams.md), [async cancellation, completion, callbacks and close](docs/winrt-async.md) |
| `winrt-foundation`, `winrt-ui`, `winrt-ui-text`, `winrt-globalization`, `winrt-bluetooth` | [Static and object methods](docs/winrt-values.md) for GUIDs, colors, weights, currency identifiers, Bluetooth and GATT |
| `winrt-uiautomation` | [UI Automation](docs/winrt-values.md#ui-automation-getters) provider host and COM threading requirements under stable observations |
| `winrt-buffer`, `winrt-http`, `winrt-networking`, `winrt-json`, `winrt-ml` | [Concrete WinRT classes](docs/winrt-values.md) including Buffer, HttpMethod, HostName, JsonValue and ML descriptors |
| `winrt-string`, `winrt-error`, `all-winrt-helpers` | [HSTRING and Error](docs/winrt-values.md#error-and-string-bridges), or all the dedicated WinRT helpers including their dependencies |
| `flags-*`, `all-flags` | [Flag methods](docs/flags-consumer.md) across Win32, WinRT and WDK |
| `handles-*`, `all-handles` | [Handle sentinel methods](docs/handles.md) across Win32 and WDK |
| `projection-<upstream_feature>` | [Generated contracts](docs/projection.md) for one namespace. Use the exact casing in [Cargo.toml](specs/Cargo.toml) |
| `codegen`, `codegen-all` | Development tools capture tokens for selected domains or the dedicated free-function catalog independently of upstream feature selection |

Features are additive. For example, combine `networking-winsock` and
`flags-networking` for the four byte-order functions and socket flag methods.
Use `value-models` for expressions such as
`windows_creusot::models::value::succeeded(hr)`. The models are visible
under `cfg(creusot)` on Windows targets. `all-contracts` includes
`all-external`. Select individual domains for smaller builds.

### Choosing a namespace

Take the upstream feature from the [survey CSV](metadata/windows-inventory.csv).
For example, the generated contracts for `windows::Data::Json` use
`projection-Data_Json`. Pair it with `winrt-json` for the dedicated scalar
and parsing contracts. Likewise, combine `projection-Win32_Storage_FileSystem`
with `proof-storage` for file APIs, or `projection-Wdk_System_Threading`
with `wdk-native` for selected driver routines.

A generated constructor can record a captured delegate or a borrowed
implementation. A [release history](specs/src/projection/ownership.rs)
separates the attempt to free a resource from confirmation of success.
The generator reserves dedicated declarations even when their features
are disabled. Each namespace feature enables the Windows dependencies its
generated items need. Enabling a parent namespace does not select its
children. The bare `projection` feature loads shared predicates. Check
[the manifest](specs/Cargo.toml) for available namespace features and
[the projection guide](docs/projection.md) for scope and architecture limits.
Large combinations can exhaust compiler memory. Use the batches below.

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
and reader cursors. The [WinRT async model](docs/winrt-async.md) allows a
cancellation request to race with successful completion. In the separate
overlapped I/O model, a successful cancellation request still
leaves both the control record and the data buffer reserved. An observed
completion retires those reservations. A client must establish the actual
events and permissions. These predicates never create ownership or issue calls.
The [independent client](tests/consumer/src/histories.rs) composes transitions
to prove when a reused address represents a new operation, which nested unlock
revokes access, and how an uncontended wait and release restore a semaphore.

## Write a contract

Follow the original binding namespace under [windows](specs/src/windows).
A WinRT static method uses a native `extern_spec!` block with an `impl`
for its declaring type. For dedicated Win32 and WDK free functions, use the dotted helper.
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

Register each new dedicated free-function file once in [the catalog](specs/src/catalog.rs), in a
scope with the required Cargo feature and Rust imports. Keep generic and
stateful functions in their original namespaces too. A single file can
contain functions with different testability. Cargo tracks changes to
the included declarations. Refresh the [generated projections](docs/projection.md)
when adding a dedicated contract so the same item has a single specification.

## How the generator decides what to test

The [test compiler](runner/codegen/mod.rs) classifies each dedicated free function from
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
and [coverage ledger](docs/testability.md). Fetch the two locked workspaces
as described [below](#run-locally) first. If you add a dedicated Win32
function, also [refresh its SDK evidence](docs/sal.md#native-declaration-cross-reference). Review the generated diff, especially
changes to executable clauses. Run the same commands without `--write` to
check for drift.

```sh
python3 scripts/check-external.py --write
python3 scripts/check-constants.py --write
python3 scripts/projection.py --write
python3 scripts/projection_values.py --write
python3 scripts/check-coverage.py --write
python3 scripts/check-bindings.py --write --runner
```

## Run locally

Use stable Rust and Python 3.11+. Fetch the main workspace and the
separate WinMD tool before switching Cargo to offline mode.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path tools/winmd/Cargo.toml
export CARGO_NET_OFFLINE=true
cargo test --locked --workspace --features flag-tests,automation-tests
cargo test --locked --manifest-path tools/winmd/Cargo.toml
cargo run --locked --manifest-path tools/winmd/Cargo.toml
python3 scripts/survey-windows.py
python3 scripts/check-flags.py
python3 scripts/check-handles.py
python3 scripts/check-external.py
python3 scripts/check-constants.py
python3 scripts/check-evidence.py
python3 scripts/reactos-evidence.py --check
python3 scripts/wdk_checks.py
python3 scripts/win32_handle_results.py
python3 scripts/gdiplus_contracts.py
python3 scripts/gdiplus_checks.py
python3 scripts/winrt_values.py --portable
python3 scripts/projection.py
python3 scripts/projection_values.py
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
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --target x86_64-pc-windows-gnu --locked --features desktop-contracts,all-models
python3 scripts/check-external.py --group proof-handles-storage
python3 scripts/check-projection.py --list
python3 scripts/check-projection.py --batch 0
```

The first command translates the selected contracts and models. The
second checks a dedicated group in a fresh downstream consumer. Use
`python3 scripts/check-external.py --consumer` for every dedicated group.
For generated projections, `--list` shows zero-based batch IDs and
`--shard 1/2` and `--shard 2/2` divide them between two jobs. Run
`python3 scripts/check-projection.py` without arguments for all batches.
Give parallel jobs separate `CARGO_TARGET_DIR` paths.

Translation produces Coma and verification metadata. To run the
[proof workflow](.github/workflows/proofs.yml) locally, install Why3find
and the provers and run `bash scripts/prove.sh`. This checks the selected
consumer goals and model lemmas under the imported assumptions. The
[verification checklist](docs/coverage.md#how-to-verify-a-change)
also covers attachment tests for flags, handles and WinRT methods.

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

For the full set of campaigns, [run the native suite](docs/native-runner.md).
Its coverage report keeps observations on the surveyed APIs separate from
trait and core methods. Each row identifies the check or the gap.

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

On a provisioned Windows client, `python scripts/winrt_values.py --native`
exercises [selected activated classes and local fixtures](docs/winrt-values.md).
Use `--cross-check` with the Windows GNU target for a compile-only check.
The archived Server reports cover the campaigns identified in each report.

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
   On any host, `windows_creusot::sources()` returns the source paths,
   feature names, imports and captured tokens for every dedicated free function.
   With `codegen` alone, capture follows the enabled domain features.
   [build.rs](runner/build.rs) passes the tokens to the compiler,
   which uses Syn for modules and signatures and Creusot's
   [pearlite-syn](https://docs.rs/pearlite-syn/) for each `requires` and
   `ensures`. It generates the [Automation tests](runner/codegen/automation.rs)
   and the `wincheck` suite in the same pass. The `automation-tests` feature
   enables the separate Windows test binary. The following steps describe
   `wincheck`.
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

The `wincheck` [executable subset](runner/codegen/expr.rs) covers boolean operations,
implication, comparisons, bounded integer arithmetic, integer views, flag and NTSTATUS words, byte and UTF-16 slice lengths
and the exact optional slice capacity match used by the declarations.
Reviewed [text relations](docs/extended-text.md) also observe returned UTF-16
prefixes, directory terminators and the final backslash of a temporary path.
The generated caller initializes the destination with a nonzero sentinel
and captures its contents immediately after the call. Integer projections, constants
and intermediate computations must fit in `i128`. Division and remainder
require a nonnegative dividend and a positive constant divisor. The free
function compiler does not support quantifiers, ghost state, arbitrary
functions, arbitrary prophetic expressions or general pattern matching. The flag compiler
supports final values specifically for the two assignment methods.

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

The [binding inventory](docs/bindings.md) tracks paths, features and signatures
for dedicated calls. The [source cross-reference](metadata/native-evidence.csv)
maps dedicated Win32 functions to pinned headers and the [SAL extractor](docs/sal.md)
records detailed review candidates for a subset. The [WinMD audit](docs/winmd.md) checks
CLI metadata. The [x64 exporter](docs/bindings.md#native-parameters-on-x64)
supplies parameter facts for generated projection contracts. The [ReactOS index](docs/reactos.md) separates direct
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
