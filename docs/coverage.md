# Implementation and coverage ledger

Scope is Microsoft’s Rust `windows` projection at 0.101.0 and Creusot 0.16.0.
The separate raw binding, an xtask, publication to a registry and submission
to TFE are deferred. Git dependencies work without publishing a crate.

## Consumer guarantees

The independent client has its own lockfile and dependency graph. Its
`identity` function calls the unmodified Windows `MulDiv` binding. The
verification build must inherit the postcondition. Removing either the
dependency or its import must trigger the contractless-function lint.
The erasure test compares the release object’s disassembly, relocations and
section sizes on Windows x64 GNU. This is a regression test for that call
site. It says nothing about compilation cost or every possible application.

## Model coverage

- T1 and T2 cover [value representations and domain relations](value-models.md).
- T3 and T4 cover [permission predicates and lifecycle relations](resource-models.md).
- Seven status method specifications are loaded only by Creusot. The eight
  model lemmas are verification goals. Translation does not discharge them.
- No type predicate is automatically assumed for arbitrary user-created values.
  Handles need external ownership evidence, and raw pointers require permissions.
