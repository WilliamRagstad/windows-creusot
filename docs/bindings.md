# Binding inventory and drift checks

Each dedicated Win32 or WDK free function in [the catalog](../specs/src/catalog.rs)
has one entry in
[contracts.json](../metadata/contracts.json).
Its full Rust path links the declared signature and clauses to the generator's
[decision](../metadata/testability.json). Use that path together with the
`windows` version when comparing releases. The [SDK ledger](sdk-coverage.md) reports
dedicated contracts and [the projection guide](projection.md) explains
the generated contracts for other declarations.

| File | Recorded information |
| --- | --- |
| [contracts.json](../metadata/contracts.json) | Pinned binding revision, source file, Cargo feature, signature and every clause |
| [testability.json](../metadata/testability.json) | Eligibility, backend, one-based indices of generated postconditions and reasons for omissions |
| [bindings.json](../metadata/bindings.json) | Upstream source line, feature pair and callable signature for each `wincheck` function |
| [clauses.json](../metadata/clauses.json) | The actual predicates emitted for each `wincheck` function |

The property-test generator takes its input from [the catalog](../specs/src/catalog.rs).
The JSON files are snapshots for review and drift checks. Editing one cannot
authorize an unsafe call or change the predicates in a test.

## Generated namespace contracts

[The upstream census](../metadata/windows-inventory.csv) records a row per
projected module. Find the module feature, then look for the matching
`projection-<feature>` in [the specification manifest](../specs/Cargo.toml).
For example, the `Data_Json` row corresponds to `projection-Data_Json`.
Enable `winrt-json` separately to get the dedicated JSON clauses.

| File | Recorded information |
| --- | --- |
| [projection.csv](../metadata/projection.csv) | Per-feature declaration counts, dedicated paths, recognized result shapes, constructors, input constraints, unmodeled paths and generated trait operations |
| [unmodeled.txt](../metadata/unmodeled.txt) | Qualified free functions and inherent methods outside the current rules |
| [numeric-domains.csv](../metadata/numeric-domains.csv) | Locally named integer domains, names and distinct values. An unnamed flag combination may still be legal |
| [releases.csv](../metadata/releases.csv) | Projected wrappers and the native cleanup call used by their `Free` implementation |

[The generator](../scripts/projection.py) reads the locked Rust sources,
reserves dedicated paths and emits [per-namespace files](../specs/src/projection/generated).
The [value generator](../scripts/projection_values.py) emits named-value
predicates and release contracts. A release can preserve the bits of a
wrapper even after a resource lifetime ends. Establish ownership and
the effect on the underlying resource independently. The [release
history](../specs/src/projection/ownership.rs) distinguishes making an
attempt from observing that the resource was released.

For recognized delegates and scoped interfaces, constructor clauses
record the captured closure or borrowed implementation. They make no
promise about callback scheduling, synchronization or invocation. For
selected slices the [ABI matcher](../scripts/projection_inputs.py) checks
the actual linked function or vtable slot and the argument position to
identify narrower integer conversions. This works independently of the
WinMD parameter names. A return-code postcondition by itself leaves open
whether a different argument conversion can panic.

## Native parameters on x64

The standalone [WinMD tool](../tools/winmd) has two modes. Its default
binary compares the reviewed [CLI snapshot](winmd.md). The separate
[obligations binary](../tools/winmd/src/bin/obligations.rs) reads the pinned
`Windows.Win32.winmd` without a Windows installation and prints native
parameter data for the projection generator. To inspect that JSON locally,
run these commands from the repository root.

```sh
cargo fetch --locked --manifest-path tools/winmd/Cargo.toml
cargo test --locked --offline --manifest-path tools/winmd/Cargo.toml
cargo run --locked --offline --manifest-path tools/winmd/Cargo.toml
mkdir -p target
cargo run --quiet --locked --offline --manifest-path tools/winmd/Cargo.toml --bin obligations > target/obligations.json
```

The document records its schema, architecture, revision and source. Each
function lists the namespace, name, DLL, entry point, return type and
ordered parameters. Parameter and direct count indices are zero-based.
The export preserves the native typedef name, expands selected pointer
typedefs for depth, and records direction, optionality, reserved slots,
and direct byte or element counts. An indirect count such as the size
pointer in `GetComputerNameW` is outside this representation. A missing
relationship leaves the extent unknown. The pinned package has no
separate WDK metadata file.

The [input matcher](../scripts/projection_inputs.py) runs the exporter
itself and requires a unique DLL and entry point, matching arity and
all native parameter names in order. It also checks the public Rust
argument shape before using a native fact. A count may have disappeared
into a projected slice length. An optional output may support a size
query. A bound on address arithmetic says nothing about a live allocation,
alignment, initialization, access permission or aliasing. Consult the
[annotation guide](sal.md) for additional evidence.

## Named constants

Use the SDK symbol when it conveys the meaning of a value. The wait
[contracts](../specs/src/windows/Win32/System/Threading/wait.rs) compare
the projected result with `WAIT_FAILED.0@`. A length bound on a DWORD
instead uses `u32::MAX@`. They have the same integer value for different
reasons. The `@` view moves the value into Pearlite's mathematical integers.

For a function intended for `wincheck`, use the fully qualified path. A
plain scalar uses `windows::Win32::Globalization::CP_UTF8@`. A transparent
wrapper uses its integer field, as in
`windows::Win32::Globalization::MB_ERR_INVALID_CHARS.0@`.
The [constant checker](../scripts/check-constants.py) reads these symbols
from the inventory and resolves the reviewed integer forms in the pinned
crate. It preserves the signed word of an `NTSTATUS`. The resulting
[portable table](../runner/codegen/sdk_values.rs) lets the host compiler
generate input strategies and checks without loading Windows. Windows
tests compare each entry against the upstream typed constant.

Automation also uses this table for
`VARIANT_TRUE` and `VARIANT_FALSE`. The words for a drive bitmap or the
radix of a byte-order formula are mathematical quantities. Keep these
distinct from an unrelated SDK constant that happens to have the same value.
Some pointers need a logical address comparison. In particular, the pinned
Creusot translator rejects the integer-to-pointer cast that defines
`INVALID_HANDLE_VALUE`. Compare its address with `usize::MAX` in that model.
Archived campaigns retain their original clause text, including numeric
spellings. Use a matching revision of the ledger to validate those reports.

The [resolver](../runner/codegen/constants.rs) matches the full path and
field projection. It never guesses from a suffix or follows an arbitrary
alias. Fixed-width Rust integer limits use the [expression compiler](../runner/codegen/expr.rs)
directly. A target-dependent `usize::MAX` remains available to Creusot in
a verification-only contract.

## Reproduce the check

Run the following from the repository root with Python 3.11+ and stable Cargo.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path tools/winmd/Cargo.toml
python3 scripts/check-external.py
python3 scripts/check-constants.py
python3 scripts/survey-windows.py
python3 scripts/projection.py
python3 scripts/projection_values.py
python3 scripts/check-coverage.py
python3 scripts/check-bindings.py --inventory --runner
```

The [catalog check](../scripts/check-external.py) compares each dedicated
Win32 and WDK namespace
with its directory, checks feature dependencies and rejects duplicate IDs or
unregistered files. The [coverage check](../scripts/check-coverage.py)
reproduces the compiler decisions and [ledger](testability.md).
The [CLI binding check](../scripts/check-bindings.py) reads the installed
Windows x64 GNU package metadata from Cargo's locked dependency graph.

* Without flags, it selects functions by the `wincheck` backend and compares
  each ordered parameter list and return type to Microsoft's generated Rust
  binding. It ignores argument names, local binding mutability and formatting.
  Reference mutability, element types and optionality still matter.
* `--runner` also compares all selected IDs with `wincheck --list` and
  checks the exact generated predicates in a dry run. Neither calls Windows.
* `--inventory` counts public declarations at the start of lines in Win32
  module sources. These gross counts include conditional declarations,
  omit methods, and do not measure verified API coverage.

## Review a binding update

1. Review the upstream source and update the exact crate pin and lockfiles.
2. Run the check. Resolve signature and feature mismatches by reviewing the
   Rust binding, native contract, domain assumptions and test adapter.
3. [Refresh the snapshots](../README.md#how-the-generator-decides-what-to-test)
   and inspect the diff. Check for changes in the selected backend,
   unsupported clauses and signatures.
4. Rerun the default checks, downstream verification and native tests.

The CLI audit handles the non-generic unsafe functions accepted by `wincheck`.
Type aliases and behavioral changes can preserve signature text. This gate
complements the Creusot, Rust compilation and Windows checks.

## Match CI observations to the reviewed clauses

With `--runner`, the audit runs one input-only case per CLI function.
It checks all preconditions and the selected postconditions in their
original order, then compares them to [clauses.json](../metadata/clauses.json).

The [report check](../scripts/check-report.py) validates a full unsharded,
seed-42 CI campaign using Python 3.11+. It rejects missing functions, changed
predicates, missing or inactive clauses, wrong host builds, duplicate JSON
keys, failures, replays and partial runs. It checks the entire report after
the runner exits successfully.

```sh
python3 scripts/check-report.py windows.json --expect-build 20348
```

## Downstream attachment by family

With Creusot 0.16.0 and the pinned nightly, run the downstream checks
from the repository root. Start with one group when diagnosing a failure.

```sh
python3 scripts/check-external.py --group baseline
python3 scripts/check-external.py --group proof-handles-storage --group wdk-native
python3 scripts/check-external.py --consumer
python3 scripts/winrt_values.py --consumer
bash scripts/check-consumer.sh
```

`check-external.py` places each `proof-handles-*`, `proof-win32-*` and
`wdk-*` feature in its own group. The remaining dedicated free functions
share `baseline`. With `--consumer` and no group selection it checks every
catalog entry once. The [audit helper](../runner/examples/external.rs)
takes the same `windows_creusot::sources()` tokens as the property compiler.
It parses nested modules and Rust signatures with Syn and clauses with
Pearlite. Each caller uses the source's type imports and directly calls
the original binding. The independent workspace denies contractless calls.

The checker verifies every imported precondition and postcondition index
and its original source path, even where no native adapter exists. The
[WinRT checker](winrt-values.md) exercises the dedicated methods and
companion bridges. The [independent consumer](../tests/consumer) includes
negative controls and examples of projection and history contracts.

For generated namespace declarations, [the batch translator](../scripts/check-projection.py)
groups features by projected size and dependency overlap. `--list` prints
the zero-based batch ID, count, source size and upstream feature names.
Individual batch IDs can change after regeneration. `--shard` uses
one-based numbering. Omit selectors to translate every batch.

```sh
python3 scripts/check-projection.py --list
python3 scripts/check-projection.py --batch 0
python3 scripts/check-projection.py --shard 1/2
python3 scripts/check-projection.py --shard 2/2
```

These checks translate code without running a solver or invoking Windows.
See [coverage and verification](coverage.md#how-to-verify-a-change) for
solver, release and native checks.
