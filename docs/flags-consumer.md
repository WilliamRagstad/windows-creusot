# Checking imported flag contracts

The [flag inventory](../metadata/flags.json) covers 179 transparent integer
types from 11 Win32 namespaces. Each type has six external method contracts,
for 1,074 in total. These are Rust methods in `windows` 0.101.0. They add
no Win32 functions to the native test runner.

## Reproduce the checks

On Linux, use Python 3, Rust `nightly-2026-10-26` with the
`x86_64-pc-windows-gnu` target, and Creusot 0.16.0. Put `cargo-creusot`
and `creusot-rustc` on PATH if building from source. From the repository root,
run both checks.

```sh
python3 scripts/check-flags.py
python3 scripts/check-flags-consumer.py
```

The [source check](../scripts/check-flags.py) compares the pinned bindings
with the reviewed implementation pattern and checks feature selection,
the inventory and the generated catalog. Review any upstream changes before
regenerating with `python3 scripts/check-flags.py --write`.

The [consumer check](../scripts/check-flags-consumer.py) creates a fresh
temporary Cargo workspace using the [consumer lockfile](../tests/consumer/Cargo.lock).
It enables `all-flags` on the real specification crate and imports it with
`use windows_creusot as _;`. Each caller uses an ordinary method or operator
on the binding type. No caller repeats its callee's postcondition.

| Consumer expression | Required fact about the underlying words |
| --- | --- |
| `a.contains(b)` | The result is true exactly when `(a & b) == b`. |
| `a \| b`, `a & b`, `!a` | The result is the corresponding bitwise operation at the binding's width and signedness. |
| `*a \|= b`, `*a &= b` | The final word equals the operation on the initial word and `b`. |

The generated crate denies contractless external calls. The script checks each
caller's Coma output for the expected binding type and imported postcondition.
A missing goal, a changed operator or a mismatch between initial and final
state fails the check. Compiler upgrades may require reviewing the Coma
format as well as the contracts.

This tests downstream attachment using `--only coma`. It runs no solver
or Windows executable. The contracts describe bit operations on arbitrary
words. Each API determines which combinations of bits are valid inputs.

## Run the generated property tests on Windows

```powershell
cargo test --locked -p windows-creusot-test --features flag-tests --test flag_bindings
```

The [development feature](../runner/Cargo.toml) captures the same six
`extern_spec!` implementations used in verification. The
[compiler](../runner/codegen/flags.rs) parses their Pearlite expressions,
checks receiver types and maps `self`, `^self`, `other` and `result` to the
values observed before and after the operation. An unknown operation,
incomplete method set or unsupported clause is a build error.

The [driver](../runner/tests/flag_bindings.rs) runs 512 generated pairs per
type with seed 42. Inputs mix arbitrary bit patterns, boundary values, equal
words and complements. It shrinks a failing pair. The six assertions on
each pair come from the contracts. A successful campaign evaluates 549,888
postconditions per Windows host. The test binary exercises Rust methods
and stays separate from the `wincheck.exe` report of native Win32 calls.
On other hosts, the compiler tests validate all generated types and methods.
