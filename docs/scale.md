# Contract capacity check

The scale test exercises 1,000 **synthetic** external contracts on the
Windows GNU target. This count measures how many names and obligations the
specification pipeline can carry through to a consumer. It contributes
zero APIs to the Windows coverage inventory.

## Run locally

Use Linux with Python 3, Creusot 0.16.0 and its pinned Rust toolchain
(`nightly-2026-10-26`, including `x86_64-pc-windows-gnu`). Run from the
repository root.

```sh
bash scripts/check-scale.sh
```

The check uses the installed Creusot toolchain. For a source build, put
`cargo-creusot` and `creusot-rustc` on PATH. The script creates an isolated
temporary Cargo workspace, removes it on exit and caches compiler outputs
in the ignored `target/scale` directory. To reuse dependencies after
`bash scripts/check-consumer.sh`, set
`CARGO_TARGET_DIR="$PWD/tests/consumer/target/creusot"` for this check.

## What must pass

1. A fixture crate exposes 25 namespaces, each containing the same 40 short
   function names. The functions return their integer argument.
2. A separate specification crate imports the actual private `win32_spec!`
   and `catalog!` macros from [the library](../specs/src/lib.rs). It registers
   one file per namespace under a fixture-only feature. Each function gets
   a unique integer in both its precondition and its postcondition.
3. A downstream client loads the specification crate anonymously, denies
   Creusot's contractless-call lint and calls every external function.
4. [The inspector](../scripts/check-scale.py) requires exactly 1,000 caller
   translations. Each must reference the correct short name and contain
   its own expected integer in both imported clauses. Losing a namespace,
   swapping declarations or accepting only a successful compiler exit code
   would invalidate this test.

Creusot translates the client with `--only coma`. This check does not
run a theorem prover, call the Windows APIs, or exercise runtime generators.
The native CI jobs and [consumer erasure check](../scripts/check-erasure.sh)
cover different properties.
