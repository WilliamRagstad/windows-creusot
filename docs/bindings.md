# Binding inventory and drift checks

Each Win32 or WDK free function specified here has one entry in
[contracts.json](../metadata/contracts.json).
Its full Rust path links the declared signature and clauses to the generator's
[decision](../metadata/testability.json). Use that path together with the
`windows` version when comparing releases.

| File | Recorded information |
| --- | --- |
| [contracts.json](../metadata/contracts.json) | Pinned binding revision, source file, Cargo feature, signature and every clause |
| [testability.json](../metadata/testability.json) | Eligibility, backend, one-based indices of generated postconditions and reasons for omissions |
| [bindings.json](../metadata/bindings.json) | Upstream source line, feature pair and callable signature for each `wincheck` function |
| [clauses.json](../metadata/clauses.json) | The actual predicates emitted for each `wincheck` function |

The generator takes its input from [the catalog](../specs/src/catalog.rs).
The JSON files are snapshots for review and drift checks. Editing one cannot
authorize an unsafe call or change the predicates in a test.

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

The table currently has 59 entries. Automation also uses it for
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
python3 scripts/check-external.py
python3 scripts/check-constants.py
python3 scripts/survey-windows.py
python3 scripts/check-coverage.py
python3 scripts/check-bindings.py --inventory --runner
```

The [catalog check](../scripts/check-external.py) compares each Win32 and WDK namespace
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

## Downstream attachment for every free function

Run `python3 scripts/check-external.py --consumer` with Creusot 0.16.0 to
translate all 488 caller probes. The [audit helper](../runner/examples/external.rs)
uses the same structured `windows_creusot::sources()` declarations as the
property compiler. It records the original path, signature and parsed
clauses, then generates callers with only the source's type imports and a
direct call to the original binding. The independent workspace denies contractless calls.

The checker verifies every imported precondition and postcondition index
and its original source path, even when the test generator cannot run a
native check. This translation invokes neither a solver nor a Windows API.
The [WinMD audit](winmd.md) separately covers the 73 CLI projections.

The [independent consumer](../tests/consumer/src/winrt.rs) checks three
WinRT associated functions separately. Run `bash scripts/check-consumer.sh`
to check attachment of the original GUID and ARGB postconditions. These
helpers need WinRT activation and have no native test adapter. Find the
other binding families in the [projection inventory](windows-inventory.md)
and [survey](beyond-win32.md).
