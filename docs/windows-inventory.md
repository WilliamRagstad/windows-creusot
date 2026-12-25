# Windows projection inventory

The [locked Rust projection](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows) in `windows 0.101.0` has
**671 feature-gated modules**. The [namespace CSV](../metadata/windows-inventory.csv)
lists every module with its exact Rust path and Cargo feature. These counts describe the
upstream API surface. The [contract ledger](coverage.md) tracks implemented specifications.

## Call shapes

| Projection | Modules | Free functions | Instance | Associated | Result | Async |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| WinRT | 315 | 0 | 28,444 | 4,520 | 32,775 | 2,441 |
| Wdk | 21 | 2,641 | 8 | 0 | 0 | 0 |
| Win32 | 335 | 18,121 | 40,728 | 48 | 37,764 | 0 |

Instance and associated columns count public inherent functions with and without a
receiver, respectively. **Result** counts the subset returning a direct
`windows_core::Result<T>`. **Async** counts the subset of those results carrying
`windows_future::IAsyncAction`, `IAsyncOperation`, either progress variant or a local
alias to one of them. Neither column counts free functions.

## Data and named constants

| Projection | Records | Unions | Wrappers | Enums | Flags | Sentinels | Aliases | Constants | Associated constants |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| WinRT | 97 | 0 | 0 | 1,440 | 128 | 0 | 10 | 0 | 8,145 |
| Wdk | 2,283 | 438 | 456 | 0 | 1 | 7 | 910 | 7,911 | 0 |
| Win32 | 13,385 | 1,316 | 7,773 | 0 | 856 | 221 | 2,981 | 153,596 | 236 |

Records include public field-bearing structs, including generated nested records.
WinRT enums are tuple structs with enum metadata. Win32 and Wdk use transparent
wrappers for several purposes, including handles and enum values. The wrappers
column keeps them together. **Flags** counts the subset with both an inherent
`contains` method and a `BitOr` implementation. **Sentinels** counts `is_invalid`
methods. Aliases count `pub type` declarations, including callback signatures.
Named constants occur both at module scope and on individual types.

## Windows Runtime by root

WinRT spans 18 roots and 32,964 inherent members.
Of these, 32,775 (99.4%) return a
projected `Result`. A free-function inventory would miss all of these calls.
A class and its interfaces can expose the same operation on different Rust types.

| Root | Modules | Instance | Associated | Async | Classes | Static classes | Interfaces | Delegates | Records | Enums | Flags |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [`AI`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/AI) | 7 | 324 | 103 | 11 | 54 | 1 | 118 | 0 | 0 | 11 | 0 |
| [`ApplicationModel`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/ApplicationModel) | 50 | 4,080 | 521 | 544 | 570 | 37 | 922 | 6 | 3 | 220 | 15 |
| [`Data`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Data) | 8 | 721 | 52 | 20 | 34 | 3 | 60 | 2 | 1 | 8 | 1 |
| [`Devices`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Devices) | 49 | 3,732 | 865 | 414 | 526 | 20 | 939 | 3 | 12 | 254 | 23 |
| [`Foundation`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Foundation) | 5 | 395 | 86 | 5 | 19 | 4 | 44 | 3 | 6 | 17 | 2 |
| [`Gaming`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Gaming) | 10 | 314 | 75 | 33 | 35 | 4 | 69 | 2 | 9 | 31 | 7 |
| [`Globalization`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Globalization) | 6 | 359 | 281 | 0 | 19 | 6 | 63 | 0 | 0 | 15 | 0 |
| [`Graphics`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Graphics) | 16 | 1,218 | 140 | 74 | 163 | 4 | 274 | 3 | 17 | 75 | 5 |
| [`Management`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Management) | 8 | 452 | 50 | 46 | 51 | 5 | 87 | 1 | 1 | 24 | 6 |
| [`Media`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Media) | 34 | 4,009 | 550 | 251 | 510 | 25 | 832 | 9 | 8 | 237 | 4 |
| [`Networking`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Networking) | 11 | 1,442 | 187 | 142 | 201 | 13 | 357 | 5 | 8 | 95 | 8 |
| [`Perception`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Perception) | 7 | 128 | 41 | 14 | 31 | 5 | 52 | 0 | 7 | 8 | 0 |
| [`Security`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Security) | 20 | 654 | 377 | 165 | 112 | 28 | 234 | 2 | 1 | 75 | 7 |
| [`Services`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Services) | 7 | 464 | 64 | 78 | 74 | 8 | 120 | 0 | 1 | 37 | 4 |
| [`Storage`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Storage) | 10 | 1,296 | 166 | 375 | 101 | 12 | 192 | 3 | 2 | 59 | 11 |
| [`System`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/System) | 20 | 474 | 342 | 91 | 121 | 39 | 259 | 6 | 0 | 68 | 6 |
| [`UI`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/UI) | 38 | 7,192 | 493 | 100 | 519 | 19 | 848 | 13 | 18 | 188 | 29 |
| [`Web`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Web) | 9 | 1,190 | 127 | 78 | 94 | 2 | 165 | 0 | 3 | 18 | 0 |
| **All WinRT** | 315 | 28,444 | 4,520 | 2,441 | 3,234 | 235 | 5,635 | 58 | 97 | 1,440 | 128 |

Classes use an `IUnknown` wrapper and class metadata. Static classes use unit structs.
Interfaces include generated activation and factory interfaces, even when their
methods are exposed through a class. Delegates include generic handlers.
The Win32 projection separately defines 6,926
COM-style interfaces in this tree.

### Re-exported types

The 34 WinRT re-exports in [Foundation](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Foundation)
point to the `windows-time`, `windows-future`, `windows-reference`,
`windows-collections` and `windows-numerics` crates. For example, `DateTime`,
`IAsyncOperation`, `IVectorView` and `Vector3` are declared in those packages.
Their own methods lie outside this source census. The CSV counts each `pub use`
separately. The `windows::core` re-export in `src/lib.rs` is also outside this tree.

## Windows Driver Kit

| Module | Free functions | Records | Unions | Wrappers | Flags | Sentinels |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [`Wdk`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Devices`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Devices) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Devices::Bluetooth`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Devices/Bluetooth) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Devices::HumanInterfaceDevice`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Devices/HumanInterfaceDevice) | 5 | 2 | 0 | 0 | 0 | 0 |
| [`Wdk::Foundation`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Foundation) | 2 | 91 | 27 | 48 | 0 | 1 |
| [`Wdk::Graphics`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Graphics) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Graphics::Direct3D`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Graphics/Direct3D) | 175 | 875 | 153 | 143 | 0 | 0 |
| [`Wdk::NetworkManagement`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/NetworkManagement) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::NetworkManagement::Ndis`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/NetworkManagement/Ndis) | 107 | 149 | 9 | 58 | 0 | 4 |
| [`Wdk::NetworkManagement::WindowsFilteringPlatform`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/NetworkManagement/WindowsFilteringPlatform) | 149 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Storage`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Storage) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::Storage::FileSystem`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Storage/FileSystem) | 669 | 255 | 14 | 32 | 1 | 0 |
| [`Wdk::Storage::FileSystem::Minifilters`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/Storage/FileSystem/Minifilters) | 266 | 72 | 8 | 11 | 0 | 1 |
| [`Wdk::System`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System) | 0 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::System::IO`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/IO) | 1 | 0 | 0 | 0 | 0 | 0 |
| [`Wdk::System::Memory`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/Memory) | 6 | 0 | 0 | 1 | 0 | 0 |
| [`Wdk::System::OfflineRegistry`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/OfflineRegistry) | 24 | 0 | 0 | 1 | 0 | 1 |
| [`Wdk::System::Registry`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/Registry) | 50 | 7 | 0 | 3 | 0 | 0 |
| [`Wdk::System::SystemInformation`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/SystemInformation) | 6 | 0 | 0 | 1 | 0 | 0 |
| [`Wdk::System::SystemServices`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/SystemServices) | 1,157 | 832 | 227 | 155 | 0 | 0 |
| [`Wdk::System::Threading`](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Wdk/System/Threading) | 24 | 0 | 0 | 3 | 0 | 0 |

### Link targets of Wdk free functions

Each entry comes from a `windows_core::link!` declaration inside a public function.
The imported library alone does not establish whether an operation may run in a
user-mode test process. Check the execution environment, caller obligations and
lifetime rules of each binding before designing a test adapter.

| Import name | Wdk functions |
| --- | ---: |
| `ntoskrnl.exe` | 1,234 |
| `ntdll.dll` | 563 |
| `fltmgr.sys` | 266 |
| `gdi32.dll` | 171 |
| `fwpuclnt.dll` | 146 |
| `ndis.sys` | 107 |
| `clfs.sys` | 58 |
| `hal.dll` | 27 |
| `offreg.dll` | 24 |
| `ksecdd.sys` | 19 |
| `secur32.dll` | 8 |
| `pshed.dll` | 6 |
| `vhfum.dll` | 5 |
| `api-ms-win-dx-d3dkmt-l1-1-4.dll` | 3 |
| `fwpkclnt.sys` | 3 |
| `api-ms-win-dx-d3dkmt-l1-1-6.dll` | 1 |

## Scope and reproducibility

The [survey script](../scripts/survey-windows.py) reads every generated
`src/Windows/**/mod.rs` before conditional compilation, including namespace
containers with no direct items. It checks Cargo features, parent gates and module
declarations. Architecture-specific declarations can therefore appear more than
once. A module's feature may need additional dependency features to expose an item.

Counts omit ABI vtables, trait methods, private helpers, hand-written extensions,
companion-crate implementations and the root module. They measure Rust declarations,
with no guarantee of distinct native exports, OS availability or contract strength.
The scanner checks the generated format of this pinned version. Revisit the format
checks when updating the package.

Run `cargo fetch --locked` once. Then run `python3 scripts/survey-windows.py`
offline to check both files. Use `--write` to refresh them after reviewing an update.
