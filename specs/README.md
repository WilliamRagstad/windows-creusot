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

## Select the contracts your caller needs

The [SDK ledger](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/sdk-coverage.md)
lists dedicated contracts. The [projection guide](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/projection.md)
describes the separate generated namespace features and coverage gaps.

| Need | Features |
| --- | --- |
| Dedicated free functions | Use individual domains, `desktop-contracts` for the smaller proof client, or `all-contracts` for the full dedicated catalog. `desktop-external` and `all-external` group the original and expanded `proof-*` families. |
| File handles and completion | Combine `proof-storage`, `proof-io`, `proof-handles-storage`, `handles-foundation` and `resource-models`. A successful handle check alone carries no ownership. |
| Win32 results and values | `proof-handle-results` gathers the `proof-handles-*` groups. `proof-win32-scalar`, `proof-win32-gdiplus`, `proof-win32-icu` and `proof-win32-snmp` cover additional domains. |
| WinRT values and objects | Select `winrt-foundation`, `winrt-ui`, `winrt-ui-text`, `winrt-uiautomation`, `winrt-globalization`, `winrt-bluetooth`, `winrt-buffer`, `winrt-http`, `winrt-networking`, `winrt-json` or `winrt-ml`. `all-winrt-helpers` includes the `winrt-string` and `winrt-error` bridges. |
| Driver routines | `wdk-bit-scan`, `wdk-services`, `wdk-files`, `wdk-native`, `wdk-kernel` and `wdk-wfp` cover selected [driver operations](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/wdk-operations.md). Execution context and permissions remain caller obligations. |
| Flag and sentinel methods | `flags-*` and `handles-*` groups include `flags-runtime-storage`, `flags-wdk` and `handles-wdk`. The aggregates are `all-flags` and `all-handles`. |
| Values and histories | `all-models` groups `value-models`, `resource-models`, `winrt-stream-models` and `winrt-async-models`. Clients supply observed events, lifetimes and permissions. |

For generated contracts use the exact upstream feature name prefixed
with `projection-`. Examples include `projection-Data_Json`,
`projection-Win32_Foundation` and `projection-Wdk_System_Threading`.
The bare `projection` feature loads shared predicates. Check
[Cargo.toml](https://github.com/WilliamRagstad/windows-creusot/blob/main/specs/Cargo.toml)
for available groups. A namespace feature can supply only an input bound
or an error-code constraint on a particular API. Dedicated declarations
remain reserved. For example, combine `projection-Data_Json` and
`winrt-json` to include both the generated and the concrete JSON contracts.

The [testability ledger](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/testability.md)
explains which dedicated free functions the separate runner can check on
Windows. Creusot receives every clause of each selected contract.
Use small feature sets to keep compiler memory bounded. The repository
provides [batched translation checks](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/bindings.md#downstream-attachment-by-family).

Pin the Git revision or commit your lockfile. Keep the runner and the
`codegen` and `codegen-all` tooling features out of application dependencies.
With no domain enabled the crate contributes no external contracts.
The release build needs neither this dependency nor the verifier.

See the [consumer example and feature guide](https://github.com/WilliamRagstad/windows-creusot#use-from-another-crate),
the [survey beyond Win32](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/beyond-win32.md)
and [coverage and limitations](https://github.com/WilliamRagstad/windows-creusot/blob/main/docs/coverage.md).
External specifications are assumptions about the binding and operating
system. Check each declared domain before relying on its guarantees.
