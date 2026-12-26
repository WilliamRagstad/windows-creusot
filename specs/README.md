# windows-creusot

External Creusot specifications for Microsoft's `windows = 0.101.0`.
Use the original binding types and functions. Enable a domain only in the
verification build, then load the external contracts with
`#[cfg(creusot)] use windows_creusot as _;`.

```toml
[features]
verify = ["dep:windows-creusot", "dep:creusot-std"]

[dependencies]
windows = { version = "=0.101.0", features = ["Win32_System_WindowsProgramming"] }
windows-creusot = { git = "https://github.com/WilliamRagstad/windows-creusot", optional = true, features = ["system-windows-programming"] }
creusot-std = { version = "=0.16.0", optional = true }

[dev-dependencies]
creusot-std = "=0.16.0"
```

Prefer individual domains. For example, combine `proof-storage`, `proof-io`,
`handles-foundation` and `resource-models` to reason about file handles and
completion. The `all-contracts` feature selects every Win32 and WDK free function
in the catalog. The older `all-external` group still enables the `proof-*`
features and their dependencies. Flag, handle and model groups remain
separately selectable. A sentinel test cannot establish resource ownership.

For WinRT, select `winrt-foundation` to verify `GuidHelper::Equals` and
`GuidHelper::Empty`, or `winrt-ui` for `ColorHelper::FromArgb`. The
`all-winrt-helpers` feature enables both. These contracts constrain
successful results and allow errors. For WinRT mask operations choose
an individual group such as `flags-runtime-storage`. The WDK groups
`flags-wdk` and `handles-wdk` describe bit operations and handle
sentinels. They give no permissions to call driver routines.

Use `wdk-bit-scan` for the two bit-position queries. Free functions follow
their original namespaces under `src/windows/Win32` and `src/windows/Wdk`.
The [testability ledger](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/testability.md)
explains which clauses the separate runner can check on Windows. Creusot
receives every clause of each selected contract.

Pin the Git revision or commit your lockfile. Keep the runner and the
`codegen` and `codegen-all` tooling features out of application dependencies.
With no domain enabled the crate contributes no external contracts.
The release build needs neither this dependency nor the verifier.

See the [consumer example and feature guide](https://github.com/WilliamRagstad/windows-creusot#use-from-another-crate),
the [survey beyond Win32](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/beyond-win32.md)
and [coverage and limitations](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/coverage.md).
External specifications are assumptions about the binding and operating
system. Check each declared domain before relying on its guarantees.

## Inspect contracts on the build host

With `codegen`, `sources()` returns the enabled free functions in catalog
order. Each `Source` retains its file, feature and imports. Each `Contract`
contains the module path, original `syn::Signature`, `pearlite_syn::Term`
preconditions and `pearlite_syn::EnsuresTerm` postconditions. This preserves
explicit result binders. The verification expansion still emits Creusot's
native `extern_spec!`.

`logic_definitions()` reads the corresponding model modules. It preserves
the path, imports, attributes and Rust body of each `#[logic]` function.
A single `pearlite!` body also yields a parsed term, including local bindings
in a block. Proof lemmas with empty bodies remain available for inspection.
The test generator decides which terms can run against observed inputs and
outputs.

Use `codegen-all` to inspect every free-function file and model without
enabling the matching Windows binding features. Flag methods are selected
separately. For an enabled flag group, `flag_declarations()` returns a
`FlagDeclaration` per method with its projected type and optional trait.
These tooling APIs replace the old `Source.tokens` and flag token streams.
The capture code and its parser dependencies are optional.

Run the model inventory check from the workspace root.

```sh
cargo test --locked -p windows-creusot --features codegen-all --test capture
```
