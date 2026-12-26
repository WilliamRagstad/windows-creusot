# Native Windows conformance

[Windows CI](../.github/workflows/windows.yml) calls the pinned Rust bindings on
Windows Server 2022 and 2025 x64. Open the **coverage** job summary for each
build. Download its `coverage-windows-*-x64` artifact to inspect individual
declarations, skipped operations and counts. All instrumentation stays in
the runner. An application importing the specifications gains no runtime
dependency on these probes.

## Why keep the projection, translation and runner?

Consider [`GlobalFree`](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-globalfree).
The native API returns null on successful release. The
[pinned binding](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Foundation/mod.rs)
treats a null handle as invalid and constructs an `Err`. Retrying the free
because of that `Err` can attempt to release the same allocation twice.
The [state test](../runner/state/src/main.rs) allocates, writes, resizes and
frees a real block and checks the Rust result.

* **Projection** is how the crate converts the Windows ABI into Rust types,
  inputs and results. A `Result<T>` can reflect a failed HRESULT, a last-error
  conversion or rejection of a null interface after success. An array parameter
  can also supply a count narrowed to a 32-bit integer. The generator follows
  these patterns once across the crate. Only dedicated or additional family
  rules can supply facts like the actual text written into a successful output.
* **Namespaces** follow the crate's Cargo features. Opt into the declarations
  a caller needs. A reserved dedicated path prevents two competing specifications
  when Cargo unifies dependencies. Translation runs in batches to keep rustc
  memory bounded and to expose missing feature dependencies.
* **Translation** loads the declarations into Creusot and produces proof
  obligations. Separate consumer tests inspect attachment and clause origins.
  Proofs can establish properties of callers assuming the imported facts.
* **Native testing** executes a finite set of calls. It can disprove a universal
  claim with a single conforming input. A passing run establishes agreement on
  those observations. It leaves other inputs, possible interleavings, versions,
  resources and the completeness of the preconditions open.

## Reproduce the campaign

Run in a fresh checkout with stable Rust, Python 3.11 or newer and the Windows
SDK. These commands target Server 2025 x64. Set the build to 20348 for Server
2022. The first command to the Python runner can also be used on Linux to
inspect the plan. It makes no calls to the Windows APIs.

```powershell
cargo fetch --locked
cargo fetch --locked --manifest-path tools/winmd/Cargo.toml
python runner/native.py --plan
$build = 26100
$commit = git rev-parse HEAD
$dir = "runs/$commit/$build"
foreach ($suite in "properties","winrt","icu","gdiplus","state","wdk","gdi","nls","address","paths","sync","values") {
    python runner/native.py --suite $suite --build $build --commit $commit --dest $dir
    if ($LASTEXITCODE) { throw "Campaign failed for $suite" }
}
python runner/native.py --merge $dir --build $build --commit $commit --dest $dir
```

CI splits the value probes into four complementary shards. To reproduce them
use `--suite values --shard 1/4` through `4/4` in place of the unsharded
values run. Use a fresh directory when switching between modes.

| Campaign | What it observes |
| --- | --- |
| [properties](../runner/native.py) | 10,000 calls for each CLI function with seed 42, [Automation](extended-com-network.md) boundaries and generated [flag checks](flags-consumer.md) |
| [values](../runner/values/run.py) | Default representations, clone equality and sentinel predicates. Numeric patterns include both sign boundaries, zero and all ones. Pointer words are never dereferenced or passed to the OS. Records use typed equality and initialized fields. |
| [ICU](native-icu.md) and [GDI+](native-gdiplus.md) | Generated predicate checks on actual return values, with separate input and ownership fixtures |
| [WinRT](winrt-values.md) | Static values, optional WinML objects, JSON, buffers, stream round trips and property values |
| [state](../runner/state/src/main.rs) | Event aliases across close, NT object queries, owned memory and handles, OLE byte and Boolean conversions, core status methods |
| [WDK](../runner/wdk/README.md) | User-mode `ntdll` imports on local bitmaps, counted strings, times, SIDs and security descriptors |
| [GDI](../runner/gdi/src/main.rs) and [synchronization](../runner/sync/src/main.rs) | In-memory drawing, clipping, region geometry, mutex recursion, waits, semaphore counts and local threads |
| [NLS](../runner/nls/README.md), [addresses](../runner/address/README.md) and [paths](../runner/paths/README.md) | Text and calendar results, in-memory address round trips, WinSock events, owned temporary file and path lifetimes |

## Reading an artifact

* `declarations.csv` covers the 94,510 free and inherent source declarations.
  Rows preserve the survey's architecture-specific variants. A Rust method
  call can be entirely local to the binding.
* `auxiliary.csv` covers the 57,411 separately counted trait and core
  specifications. These include the five trait operators per flag type,
  clone, default, free, status and error/string bridge operations.
* `native.json` contains the build, commit, evidence rows, call counts and
  explicit setup skips. When two suites exercise the same API, `by_suite`
  preserves both observations. A declaration appears only once in the totals.
  The original CLI report has the detailed active/inactive clause counts.
  The totals omit uninstrumented setup and cleanup calls.

A **contract** row has an executable check derived from the specifications.
It does not imply every implication antecedent or failure arm was exercised.
A **scenario** row has an independent assertion about a particular input,
output or transition. A **domain** row records a call under input requirements
only. **Unavailable** records a specific missing prerequisite on that build.
**Untested** means there is no native evidence for this declaration, even
if it has been translated or appears in a successful proof.

The merge rejects missing required calls, unexpected overlaps, count mismatches,
stale build or commit identifiers, and skips outside the allowed inventory.
`--require-complete` on the merge additionally requests predicate evidence for
every surveyed and auxiliary declaration. It currently fails. Neither an
unmodeled declaration nor a skipped target earns coverage. Resource and
kernel contracts still need valid fixtures in their execution context.
A user-mode call to an NT export cannot establish behavior inside a driver.
