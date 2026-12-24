# Binding inventory and drift checks

[metadata/bindings.json](../metadata/bindings.json) records the exact
`windows` version, upstream commit, source line, feature pair and callable
signature for each native CLI function. The ID is the full Rust path.
Store the version with that ID when comparing across binding releases.

## Reproduce the check

Run the following from the repository root with Python 3.10+ and stable Cargo.

```sh
cargo fetch --locked
python3 scripts/check-bindings.py --inventory --runner
```

Only the fetch needs network access. The [check](../scripts/check-bindings.py)
uses Cargo's locked, offline package metadata for the Windows x64 GNU target.
It resolves the registry source and its packaged Git revision. It compares
the dotted namespace with the source directory, requires a matching Cargo
domain feature and checks the ordered parameter types and return type
against Microsoft's generated Rust binding. It ignores argument names,
local binding mutability and formatting. Reference mutability, element
types and optionality still matter.

* Without flags, the script checks source signatures and the saved snapshot.
* `--runner` also compares all full IDs with the host's generated
  `wincheck --list`. This catches declarations omitted from the catalog.
  Listing does not call Windows.
* `--inventory` counts public declarations at the start of lines in Win32
  module sources. These gross counts include conditional declarations,
  omit methods, and do not measure verified API coverage.

## Review a binding update

1. Review the upstream source and update the exact crate pin and lockfiles.
2. Run the check. Resolve signature and feature mismatches by reviewing the
   Rust binding, native contract, domain assumptions and test adapter.
3. Run `python3 scripts/check-bindings.py --write --runner` and inspect the
   diff in `metadata/bindings.json`. This updates the snapshot only. It
   cannot rewrite a declaration or bypass a signature mismatch.
4. Rerun the default check, downstream verification and native tests.

The audit recognizes the current non-generic unsafe free-function forms
in namespace files. More complex Rust syntax needs an explicit extension
and tests. Type aliases and behavioral changes can preserve signature text.
This gate complements the Creusot, Rust compilation and Windows checks.

## Match CI observations to the reviewed clauses

With `--runner`, the audit also performs one input-only case per function
and compares the compiler's ordered predicates against
[clauses.json](../metadata/clauses.json). The snapshot is a review aid.
No generated predicate reads it. Regenerate with `--write --runner` only
after reviewing source and compiler changes.

The [report check](../scripts/check-report.py) validates a full unsharded,
seed-42 CI campaign using Python 3.11+. It rejects missing functions, changed
predicates, missing or inactive clauses, wrong host builds, duplicate JSON
keys, failures, replays and partial runs. It checks the entire report after
the runner exits successfully.

```sh
python3 scripts/check-report.py windows.json --expect-build 20348
```

## Additional external functions

[external.json](../metadata/external.json) covers the other 390 free functions.
Run `python3 scripts/check-external.py` for the inventory check and add
`--consumer` to translate all 463 caller probes. The [audit helper](../runner/examples/external.rs)
parses the dotted module and Rust signature with Syn and the clauses with
Pearlite. It checks the module inventory, duplicate IDs and feature set.
The independent workspace has a strict lint against contractless calls.
The checker verifies every imported precondition and postcondition index
and its original source path. These probes are translated without invoking
a solver or calling a Windows API. The WinMD snapshot covers the 73 CLI
projections. Additional external signatures are checked by Creusot against
the pinned Rust declarations.
