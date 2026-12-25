# Binding inventory and drift checks

Each Win32 free function specified here has one entry in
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

## Reproduce the check

Run the following from the repository root with Python 3.11+ and stable Cargo.

```sh
cargo fetch --locked
python3 scripts/check-external.py
python3 scripts/check-coverage.py
python3 scripts/check-bindings.py --inventory --runner
```

The [catalog check](../scripts/check-external.py) compares each namespace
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

## Downstream attachment for every function

Run `python3 scripts/check-external.py --consumer` with Creusot 0.16.0 to
translate all 463 caller probes. The [audit helper](../runner/examples/external.rs)
takes the same `windows_creusot::sources()` tokens as the property compiler.
It parses nested modules and Rust signatures with Syn and clauses with
Pearlite. Each caller uses the source's type imports and directly calls
the original binding. The independent workspace denies contractless calls.

The checker verifies every imported precondition and postcondition index
and its original source path, even when the test generator cannot run a
native check. This translation invokes neither a solver nor a Windows API.
The [WinMD audit](winmd.md) separately covers the 73 CLI projections.
