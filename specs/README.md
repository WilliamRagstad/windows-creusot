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
completion. The `all-contracts` feature selects every Win32 free function
in the catalog. The older `all-external` group still enables the `proof-*`
features and their dependencies. Flag, handle and model groups remain
separately selectable. A sentinel test cannot establish resource ownership.

All free functions follow their original namespaces under `src/windows/Win32`.
The [testability ledger](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/testability.md)
explains which clauses the separate runner can check on Windows. Creusot
receives every clause of each selected contract.

Pin the Git revision or commit your lockfile. Keep the runner and the
`codegen` and `codegen-all` tooling features out of application dependencies.
With no domain enabled the crate contributes no external contracts.
The release build needs
neither this dependency nor the verifier.

See the [consumer example and feature guide](https://github.com/WilliamRagstad/windows-creusot#use-from-another-crate)
and [coverage and limitations](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/coverage.md).
External specifications are assumptions about the binding and operating
system. Check each declared domain before relying on its guarantees.
