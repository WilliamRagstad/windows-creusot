# Checking imported flag contracts

The [flag inventory](../metadata/flags.json) covers **985** transparent
integer types in `windows` 0.101.0. Each type has six external method
contracts for a total of **5,910**. The Windows tests exercise the Rust
operations on the original types without activating WinRT objects or
calling drivers.

| Binding family | Namespaces | Types | Method contracts |
| --- | ---: | ---: | ---: |
| Win32 | 114 | 856 | 5,136 |
| WinRT | 72 | 128 | 768 |
| WDK | 1 | 1 | 6 |
| Total | 187 | 985 | 5,910 |

## Select a domain

Enable only the groups you use. For example, `flags-storage` covers ordinary
file-system masks. Add `flags-storage-virtual` for cloud filters or virtual
disks. `all-flags` enables all 48 groups below. The default enables none.
The [manifest](../specs/Cargo.toml) lists the exact binding dependencies.

| Feature | Types | Coverage |
| --- | ---: | --- |
| `flags-ai` | 5 | DirectML and WinML |
| `flags-com` | 38 | COM, structured storage, OLE and Variant |
| `flags-devices` | 41 | Device setup, queries, communication and display |
| `flags-foundation` | 4 | Foundation |
| `flags-globalization` | 5 | Globalization |
| `flags-graphics-d3d12` | 59 | Direct3D 12 |
| `flags-graphics-desktop` | 11 | Desktop Window Manager and Direct Manipulation |
| `flags-graphics-dxgi` | 18 | DXGI |
| `flags-graphics-rendering` | 35 | Direct2D, Direct3D 11, DirectWrite, OpenGL and printing |
| `flags-graphics` | 22 | GDI |
| `flags-media` | 65 | Audio, DirectShow, Media Foundation and multimedia |
| `flags-network-management` | 25 | DNS, network management, WNet and filtering platform |
| `flags-network-services` | 10 | IP Helper, routing, Wi-Fi, firewall, HTTP Server, WinHTTP and WinINet |
| `flags-networking` | 2 | Winsock |
| `flags-security-access` | 5 | Identity providers and authorization |
| `flags-security-cryptography` | 34 | Certificate, catalog, UI and cryptography option words |
| `flags-security-identity` | 22 | AppLocker, authentication, credentials, enterprise data and WinTrust |
| `flags-security` | 9 | Base security masks |
| `flags-storage-packaging` | 11 | AppX, OPC and XPS |
| `flags-storage-virtual` | 64 | Cloud filters, projected files, operation recorder and virtual disks |
| `flags-storage` | 26 | File system |
| `flags-system-diagnostics` | 13 | Application verifier, ETW, snapshots, Tool Help, errors and recovery |
| `flags-system-io` | 14 | Console, data exchange, IOCTL and pipes |
| `flags-system-management` | 17 | Installation, Active Scripting, policy, messaging, Remote Desktop, RPC, Search and WMI |
| `flags-system-services` | 31 | Jobs, libraries, power, registry, services, shutdown, desktops and system information |
| `flags-system-virtualization` | 12 | Host compute, hypervisor and subsystem for Linux |
| `flags-system` | 33 | Debugging, memory and threading |
| `flags-ui-dialogs` | 8 | Common dialogs |
| `flags-ui-input` | 19 | DPI, keyboard, mouse, pointer, touch, controller and interaction context |
| `flags-ui-shell` | 89 | Shell and property system |
| `flags-ui-text` | 27 | Accessibility, animation, Rich Edit, IME, Ribbon and text services |
| `flags-ui` | 78 | Controls, windows and messaging |
| `flags-winrt` | 4 | Win32 interop under `Win32::System::WinRT` |
| `flags-runtime-applicationmodel` | 15 | Appointments, calls, contacts, drag and drop, email and user data |
| `flags-runtime-data` | 1 | Text prediction |
| `flags-runtime-devices` | 23 | Bluetooth, displays, pairing, geofencing, lights, printers, smart cards and USB |
| `flags-runtime-foundation` | 2 | Diagnostics and metadata |
| `flags-runtime-gaming` | 7 | Controller buttons, navigation and force feedback |
| `flags-runtime-graphics` | 5 | Direct3D, displays and printing |
| `flags-runtime-management` | 6 | Package deployment and Windows Update |
| `flags-runtime-media` | 4 | Audio, casting, mirroring and protection |
| `flags-runtime-networking` | 8 | Connectivity, host names, cellular networks, peer discovery, VPN and Xbox Live |
| `flags-runtime-security` | 7 | Web authentication, certificates and isolation |
| `flags-runtime-services` | 4 | Maps and guidance |
| `flags-runtime-storage` | 11 | File attributes, thumbnails, access cache, storage providers and streams |
| `flags-runtime-system` | 6 | Diagnostics, app requirements, remote input, threading and virtual keys |
| `flags-runtime-ui` | 29 | Composition, input, notifications, text, views and application settings |
| `flags-wdk` | 1 | `Wdk::Storage::FileSystem::NTCREATEFILE_CREATE_OPTIONS` |

For example, `flags-runtime-storage` covers
`windows::Storage::FileAttributes`. The expression
`attributes.contains(FileAttributes::ReadOnly)` tests whether every named
read-only bit is present. The contract says nothing about whether the caller
can write a file.

The [source checker](../scripts/check-flags.py) validates each transparent
type definition independently of the adjacent six method implementations.
This permits named associated constants and runtime metadata between them,
as found in WinRT and WinML. All 985 matches in the
[pinned projection](windows-inventory.md) are in the catalog.
Other flag-like types can have different operations or representations.
Run `python3 scripts/check-flags.py --remaining` to check for additional matches.
Select a narrow feature in applications to limit peak compiler memory.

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
It partitions the catalog into six disjoint groups using the
[runner manifest](../runner/Cargo.toml). The first five cover Win32.
The `flag-tests-runtime` group covers 128 WinRT types and one WDK type.
Each group selects the corresponding features on the specification crate
and imports it with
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
python scripts/test-flags.py
```

The [flag template](../specs/src/flags/mod.rs) emits six native
`extern_spec!` implementations per type for verification. The
[development feature](../runner/Cargo.toml) pairs the same method
declarations with each type and its optional trait. The
[compiler](../runner/codegen/flags.rs) parses their Pearlite expressions,
checks receiver types and maps `self`, `^self`, `other` and `result` to the
values observed before and after the operation. An unknown operation,
incomplete method set or unsupported clause is a build error.

The [driver](../runner/tests/flag_bindings.rs) runs 512 generated pairs per
type with seed 42. Inputs mix arbitrary bit patterns, boundary values, equal
words and complements. It shrinks a failing pair. The six assertions on
each pair come from the contracts. A successful campaign evaluates 3,025,920
postconditions per Windows host. The test binary exercises Rust methods
and stays separate from the `wincheck.exe` report of native Win32 calls.
On other hosts, the compiler tests validate all generated types and methods.
