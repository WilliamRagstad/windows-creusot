# Windows APIs beyond Win32

**Start with Windows Runtime values, buffers and collections.** These give
callers facts about lengths, indexing, representation and errors that transfer
to many domains. Treat the Windows Driver Kit (WDK) as a separate execution
environment. Even a function with a scalar signature needs an explicit
decision about where it may run.

This survey targets the Rust surface of [windows 0.101.0](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows).
The [generated inventory](windows-inventory.md) records all 671 modules and
the [CSV](../metadata/windows-inventory.csv) gives each feature and count.
[Coverage](sdk-coverage.md) measures the contracts in this repository.

## What the old scope missed

| Projection | Modules | Free functions | Inherent functions | Covered free | Covered inherent | Additional trait operations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Win32 | 335 | 18,121 | 40,776 | 486 | 1,077 | 4,280 |
| WinRT | 315 | 0 | 32,964 | 0 | 131 | 640 |
| WDK | 21 | 2,641 | 8 | 2 | 8 | 5 |

These are raw, feature-gated Rust declarations. An interface member and a
class forwarding to it count separately. Trait implementations, re-exported
members and extension modules do not enter the inherent denominator. The
additional trait column counts our five specifications per flag type. Seven
status methods in `windows::core` sit outside this table.

WinRT accounts for 28,444 instance and 4,520 associated functions.
**32,775 return a projected `Result`** and 2,441 return an async operation
through one. A scanner restricted to free functions finds zero. Scanning
only `windows::Win32::System::WinRT` reaches the interop layer and misses
the projected classes in `windows::Storage`, `windows::Foundation` and
the other runtime roots.

The 128 WinRT flag types give 768 exact method specifications. Only
`contains` on each type counts toward the 32,964 inherent functions.
Together with the three static helpers that leaves **32,833 inherent
WinRT members** outside the current contracts, including the bulk of
the UI, device, application and media interfaces. **2,639 WDK functions**
and **17,635 Win32 functions** also remain. None of these differences
measures the strength of the properties already specified.

## What is available now

| Feature | Binding and guarantee | Evidence and limits |
| --- | --- | --- |
| `winrt-foundation` | [GuidHelper](../specs/src/windows/Foundation/guid_helper.rs) returns equality of the two GUIDs or an all-zero GUID on the respective successful calls | [Independent consumers](../tests/consumer/src/winrt.rs) check reflexivity and all fields, including the tail. Activation errors remain possible |
| `winrt-ui` | [ColorHelper::FromArgb](../specs/src/windows/UI/color_helper.rs) preserves A, R, G and B on success | Caller proves the RGBA tuple. No display or UI activation in portable tests |
| `flags-runtime-*` | 14 independently selectable groups, including `flags-runtime-storage`, `flags-runtime-devices` and `flags-runtime-ui` | Exact word operations, including assignment post-state. Windows tests use local values |
| `flags-wdk` and `handles-wdk` | One file creation mask and seven handle predicates | Six tested word operations and seven inspected sentinel checks. A handle passing the predicate carries no ownership guarantee |
| `wdk-bit-scan` | [Least and most significant set bits](../specs/src/windows/Wdk/System/SystemServices/bit_scan.rs) with the documented zero-input sentinel | Exact power-of-two relations and downstream translation. No live driver calls |

The same mask audit also recovered the two WinML option types under
`Win32::AI::MachineLearning::WinML`. Their named associated constants come
between the type and the operations. The checker now verifies the layout
and all six implementation bodies separately.

### Using a WinRT helper

Enable `Foundation` on the pinned `windows` dependency and `winrt-foundation`
on the verification-only dependency described in the [README](../README.md#use-from-another-crate).
This is a complete example of a caller property that relies on the imported
contract.

```rust
#[cfg(creusot)]
use creusot_std::prelude::*;
#[cfg(creusot)]
use windows_creusot as _;
use windows::{Foundation::GuidHelper, core::GUID};

#[cfg_attr(creusot, ensures(match result { Ok(equal) => equal, Err(_) => true }))]
pub fn same(id: GUID) -> windows::core::Result<bool> {
    GuidHelper::Equals(id, id)
}
```

An error-only implementation would satisfy this conditional postcondition.
A future activation test must obtain and check a successful observation on
a supported host. Registration, class activation, permissions and the
returned value are separate questions. See Microsoft's definitions for
[Equals](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.guidhelper.equals?view=winrt-26100),
[Empty](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.guidhelper.empty?view=winrt-26100)
and [FromArgb](https://learn.microsoft.com/en-us/uwp/api/windows.ui.colorhelper.fromargb?view=winrt-26100).

## Candidate contracts across all 18 WinRT roots

Each row proposes a next step. The stated relationships need review against
the specific implementation and failure behavior before becoming external
assumptions. In particular a generic interface can be implemented by the
application. Start with a concrete runtime class or an explicitly trusted
implementation whenever the property depends on object behavior.

| Root | Candidate API | Useful property to establish | Missing model or test fixture |
| --- | --- | --- | --- |
| Foundation | `Uri`, `IReference<T>`, `Collections::IVectorView<T>` | Escaping for a specified alphabet, value round trips and indexing into a stable view | UTF-16 sequence, generic type identity and a mutation epoch |
| Storage | `Streams::Buffer`, `DataReader`, `DataWriter` | A successful length update stays within capacity. Reading a byte consumes exactly one available byte | Unique access to a backing store, cursor position, byte order and closed state |
| Data | `Json::JsonValue`, `JsonArray`, `Xml::Dom::XmlDocument` | Successful parse yields the expected shape. Array bounds and field lookup follow a content snapshot | Tree model, number precision, duplicate keys and parse failures |
| Web | `Http::HttpResponseMessage`, `HttpRequestMessage` | Relate a status code to success classification on one stable response. Preserve URI and method on construction | Local responses, header normalization and ownership of content |
| Globalization | `Language::IsWellFormed`, `Calendar` | Distinguish tag syntax from installed-language support. Model bounded calendar fields | Explicit locale, calendar system, time zone and data version |
| Graphics | `Imaging::BitmapBounds`, `SoftwareBitmap` | Bound row offsets and pixel access by format, stride, dimensions and plane | Checked arithmetic and access lifetime for a locked buffer |
| Media | `MediaProperties::VideoEncodingProperties`, audio frames | Relate dimensions, channel count and sample width to storage requirements | Codec-specific formats, strides and negotiated output |
| Networking | `HostName`, `Connectivity::ConnectionProfile`, `Sockets` | Canonical form on a defined input subset. Byte counts respect submitted buffers | Separate name parsing from name resolution. Use a loopback fixture for transport |
| System | `DispatcherQueue`, `Threading` | Queue results describe acceptance. Callback access needs the correct thread | Apartment, queue shutdown, reentrancy and callback lifetime |
| ApplicationModel | `DataTransfer::DataPackage`, `Package`, activation | Round-trip text on a local package view. Relate package queries to process identity | Package identity, activation kind and snapshot validity |
| UI | `ColorHelper`, `Composition`, `Input` | Extend exact channel preservation to selected value conversions. Constrain event token removal | UI thread, dispatcher, lifetime and graphics availability |
| Devices | `Enumeration::DeviceWatcher`, Bluetooth, USB | Specify legal start, stop and event sequences. Bound transfer counts | Simulated device, authorization, disconnection and pending I/O |
| Gaming | `Input::GamepadReading`, force feedback | Distinguish button masks from axis ranges. Relate timestamps only within a device session | Recorded readings, controller identity and calibration |
| Security | `Credentials::PasswordVault`, authorization replies | Track resource identity, absence and error propagation without exposing secrets | Isolated test identities and a permission model. No real credentials in tests |
| Services | `Maps::MapLocationFinder` | Conditional result shape and valid coordinates for successful replies | Deterministic recorded responses, service availability and floating-point semantics |
| Management | `Deployment::PackageManager`, update status | Track progress, cancellation and terminal result of a deployment | Disposable package state and explicit administrative permissions |
| AI | `MachineLearning::TensorFloat` | On a supported dense construction, relate shape product to element count | Dimension validation, overflow and device transfer. Exclude claims about inference accuracy |
| Perception | `Spatial::SpatialCoordinateSystem` | Distinguish missing transforms from a valid transformation between frames | Tracking epoch, coordinate frames, precision and missing sensor data |

## Four foundations and remaining work

The [stream predicates](streams.md) now cover concrete buffer revisions,
initialized bytes and reader cursors. [COM, handle and cancellation models](resource-models.md)
cover identity and accounting. Attaching state changes to a sequence of
observed native calls and testing activation still require client fixtures.

1. **Represent objects and errors.** Give `HSTRING` a sequence of UTF-16
   code units, including embedded NULs. Model nullability separately for
   pointer strings. Connect `GUID`, `HRESULT`, `Error`, `DateTime` and
   `TimeSpan` to exact representations. Define fallible conversions with
   explicit domains for negative durations and overflow. Keep `Ok` payloads
   and `Err` facts distinct. Make a caller prove a useful consequence from
   each imported postcondition.
2. **Model the backing object once.** For a concrete
   [buffer](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.ibuffer?view=winrt-26100),
   carry object identity, capacity, current length and initialized bytes.
   Aliased interface handles can refer to the same storage. A Rust `&self`
   receiver alone cannot establish that two reads observe the same state.
   Give mutating operations a permission or an explicit before/after
   snapshot. A failed operation may change state unless the API guarantees
   otherwise. Extend the approach to a stable vector view and maps.
3. **Separate starting from finishing.** A successful `ReadAsync` can return
   an operation that later fails. Track identity, status, result or error,
   cancellation requests, completion handlers and close. Model cancellation
   as a request. Capture the transferred buffer only on completion. Test
   races with a controlled scheduler and fail a campaign with no reachable
   successful observations. See [IAsyncInfo](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.iasyncinfo).
4. **Build a method-aware generator.** Extend the capture AST with declaring
   type, receiver, generic arguments, associated versus instance invocation,
   and an optional link to the defining interface. Keep the existing
   [reviewed-adapter rule](testability.md). Select a pure value generator,
   activated fixture, stateful sequence or verification-only status. Never
   drop an unsupported precondition. Generate assertions from the contract
   and keep fixture setup, cleanup and observations outside its semantics.

A useful first integration test would create an in-memory buffer, change
its length, query it through a second alias, then read a known prefix through
a reader. Include zero capacity, exact capacity and an over-capacity request
where the API defines the error. A deliberately broken length update and a
reader that never advances must both be caught. A replay records the
operation sequence, seed, host capabilities and observed results.

### Follow the defining Rust item

There are 34 re-exports under the projected Foundation modules. Resolving
`windows::Foundation` alone can omit large parts of the usable surface.

| Defining package | Reused items or missing contracts |
| --- | --- |
| `windows-core`, `windows-result`, `windows-strings` | `IUnknown`, interface identity, `GUID`, `HRESULT`, `Error`, `HSTRING` and borrowed pointer strings |
| `windows-time` | `DateTime` and `TimeSpan`, their checked conversions and units |
| `windows-collections`, `windows-reference` | `IVector`, `IMap`, iteration, reference values and borrowing |
| `windows-future` | `IAsyncAction`, `IAsyncOperation<T>`, progress and completion |
| `windows-numerics` | Vector and matrix operations, floating-point edge cases and rounding |

Resolve aliases to one external item per locked crate version. Publishing
two specifications for the same item through different import paths can
create conflicting assumptions. Future scans should also enumerate the
handwritten `src/extensions` modules. The current census excludes them.

## The WDK boundary

The [link-target inventory](windows-inventory.md#link-targets-of-wdk-free-functions)
identifies 1,234 functions importing `ntoskrnl.exe`, 563 importing
`ntdll.dll` and 266 importing `fltmgr.sys`. Classify each routine on its
own requirements. For example, Microsoft's driver documentation for
[the low bit](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindleastsignificantbit)
and [the high bit](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindmostsignificantbit)
describes the kernel entry points. The pinned Rust projection links these
two names through `ntdll.dll`. This distinction belongs in the evidence
for any future native harness. Both remain verification-only.

| WDK area | Review next | Required assumptions |
| --- | --- | --- |
| System services, system information and threading | Population counts, bitmap bounds, processor groups and time units | Pointer width, bit order, initialized storage and execution context |
| Storage, file systems and minifilters | Creation options, name lengths and callback result categories | Request lifetime, completion, cancellation and file object references |
| Registry and offline registry | Buffer queries, required sizes and sentinel checks on temporary hives | Handle kind, owned hive state and cleanup |
| Foundation, I/O and memory | Counted string descriptors, page alignment and ownership transfers | Aliasing, address space, allocation policy and IRQL |
| NDIS and filtering | Packet lengths and metadata consistency on owned synthetic buffers | Callback-specific ownership and concurrent completion |
| Direct3D and HID | Descriptor shapes, array extents and version fields | Adapter identity, driver version and device lifetime |

Keep driver execution outside the application test binary. Models involving
[execution level](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/managing-hardware-priorities),
locks or callbacks need a dedicated driver test environment and explicit
safety review. Microsoft's [windows-drivers-rs](https://github.com/microsoft/windows-drivers-rs)
is a separate projection and build ecosystem. Its type identities need
independent qualification.

## Versions and scope

Pin the binding revision and retain the actual source path for every
contract. For WinRT, also retain the defining [WinMD](https://learn.microsoft.com/uwp/winrt-cref/winmd-files)
type, interface, version and availability metadata. An SDK API contract
describes availability. A Creusot contract describes behavior.
[ApiInformation](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.metadata.apiinformation)
can test member or API-contract presence at runtime. Check activation,
threading and permissions separately. Missing prerequisites should yield
a recorded skip reason and zero credited executions.

For conformance, keep the current Server x64 checks and add a desktop
Windows client lane for WinRT activation, a packaged-app lane for identity
requirements, and ARM64 for platform-dependent representations. Record the
build, architecture, packaging, capabilities and projection version with
each replay. A passing Server test says little about an interactive desktop
or a physical sensor.

The [Windows App SDK](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/)
and WinUI 3 `Microsoft.UI` types require a separate inventory. The current
crate's `windows::UI` represents `Windows.UI`. Also outside the census are
`windows-sys`, custom projections from other WinMD files and unprojected
exports. Reuse logical models across them only after matching the relevant
ABI, ownership conventions, return shaping and actual Rust definitions.
