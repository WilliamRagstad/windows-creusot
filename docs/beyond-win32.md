# Windows APIs beyond Win32

The [survey](windows-inventory.md) records all 671 generated modules in
[windows 0.101.0](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows).
WinRT exposes its operations as methods and associated functions.
`windows::Win32::System::WinRT` contains interop APIs. For projected
runtime classes, look in `windows::Storage`, `windows::Foundation` or
another runtime root. For driver bindings, look under `windows::Wdk` and
check the entry point, execution level and memory requirements separately.

## Finding a contract

1. Locate the Rust declaration and upstream feature in the
   [module inventory](../metadata/windows-inventory.csv). A class and an
   interface forwarding the same call have separate Rust declarations.
   The source survey excludes extension modules and counts inherent
   methods separately from trait operations.
2. Check [dedicated coverage](sdk-coverage.md) and select the behavioral
   feature in [Cargo.toml](../specs/Cargo.toml). Look for generic
   [projection contracts](projection.md) under `projection-<feature>`
   independently. For example, `winrt-buffer` provides concrete capacity
   relations and `projection-Storage_Streams` adds generated facts about
   other declarations in that namespace.
3. Inspect the [namespace totals](../metadata/projection.csv) and
   [unmodeled declarations](../metadata/unmodeled.txt). The generated
   `Result` clauses often constrain only a failure code. They do not
   establish successful activation, payloads, ownership or callbacks.
   A generated delegate constructor records the captured closure. The
   calling thread, timing and number of invocations remain open.

## What is available now

| Feature | Binding and guarantee | Evidence and limits |
| --- | --- | --- |
| `winrt-foundation`, `winrt-ui` | [GuidHelper](../specs/src/windows/Foundation/guid_helper.rs) equality and zero GUID, [ColorHelper](../specs/src/windows/UI/color_helper.rs) ARGB preservation | [Independent consumers](../tests/consumer/src/winrt.rs) reason about success. Activation can fail. |
| `winrt-ui`, `winrt-ui-text`, `winrt-globalization`, `winrt-bluetooth` | [Colors, font weights, currency identifiers, Bluetooth and GATT](winrt-values.md) | Exact component or string values on success with conforming factories. A [Windows client fixture](../scripts/winrt_values.py) checks selected actual calls. |
| `winrt-uiautomation` | [Provider host and COM threading policy](winrt-values.md#ui-automation-getters) | Requires evidence of a stable, conforming provider. Missing observations exclude the call. |
| `winrt-buffer`, `winrt-http`, `winrt-networking`, `winrt-json`, `winrt-ml` | [Concrete object relations](winrt-values.md#object-relations) for buffers, HTTP methods, host names, JSON scalars, descriptors and tensors | Assumes the Microsoft classes and valid lifetimes. No guarantee about mutable state of arbitrary interface implementations. |
| `winrt-string`, `winrt-error`, `all-winrt-helpers` | [UTF-16 and HRESULT bridges](winrt-values.md#error-and-string-bridges), or the combined helper group | The bridges refer to companion crates. The aggregate excludes the separate history features. |
| `winrt-stream-models`, `winrt-async-models` | [Buffer identity and reader position](streams.md), [settlement, handlers, observation and close](winrt-async.md) | Client-maintained histories require evidence for each event. No automatic transfer of access or progress guarantee. |
| `flags-runtime-*`, `flags-wdk`, `handles-wdk` | [Flag operations](flags-consumer.md) and [handle sentinel tests](handles.md) | A mask can contain unnamed combinations. Passing a sentinel test gives no ownership permission. |
| `wdk-bit-scan`, `wdk-services`, `wdk-files`, `wdk-native`, `wdk-kernel`, `wdk-wfp` | [Driver contracts](wdk-operations.md) for bitmaps, SIDs, time, registry, mappings, waits, kernel log sequence numbers, HID and filtering | Some results are exact. Other contracts restrict only input slots or status families. Driver calls remain verification-only. |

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
A native test of this helper would need a successful observation on a
supported host. The [existing client fixture](winrt-values.md) targets a
different set of methods. Registration, class activation, permissions and the
returned value are separate questions. See Microsoft's definitions for
[Equals](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.guidhelper.equals?view=winrt-26100),
[Empty](https://learn.microsoft.com/en-us/uwp/api/windows.foundation.guidhelper.empty?view=winrt-26100)
and [FromArgb](https://learn.microsoft.com/en-us/uwp/api/windows.ui.colorhelper.fromargb?view=winrt-26100).

## Further behavioral work across the 18 WinRT roots

Each row proposes a stronger property or an additional fixture. The stated relationships need review against
the specific implementation and failure behavior before becoming external
assumptions. In particular a generic interface can be implemented by the
application. Start with a concrete runtime class or an explicitly trusted
implementation whenever the property depends on object behavior.

| Root | Candidate API | Useful property to establish | Missing model or test fixture |
| --- | --- | --- | --- |
| Foundation | `Uri`, `IReference<T>`, `Collections::IVectorView<T>` | Escaping for a specified alphabet, value round trips and indexing into a stable view | UTF-16 sequence, generic type identity and a mutation epoch |
| Storage | `Streams::Buffer`, `DataReader`, `DataWriter` | Relate the observed length after a successful update to the requested length. Check actual reader consumption against the model | Unique access to a backing store, cursor position, byte order and closed state |
| Data | `Json::JsonValue`, `JsonArray`, `Xml::Dom::XmlDocument` | Extend scalar JSON results to parsed trees, array bounds and field lookup under a content snapshot | Tree model, number precision, duplicate keys and parse failures |
| Web | `Http::HttpResponseMessage`, `HttpRequestMessage` | Relate a status code to success classification on one stable response. Preserve URI and method on construction | Local responses, header normalization and ownership of content |
| Globalization | `Language::IsWellFormed`, `Calendar` | Distinguish tag syntax from installed-language support. Model bounded calendar fields | Explicit locale, calendar system, time zone and data version |
| Graphics | `Imaging::BitmapBounds`, `SoftwareBitmap` | Bound row offsets and pixel access by format, stride, dimensions and plane | Checked arithmetic and access lifetime for a locked buffer |
| Media | `MediaProperties::VideoEncodingProperties`, audio frames | Relate dimensions, channel count and sample width to storage requirements | Codec-specific formats, strides and negotiated output |
| Networking | `HostName`, `Connectivity::ConnectionProfile`, `Sockets` | Extend raw spelling to canonical form on a defined input subset. Relate transfer counts to submitted buffers | Separate name parsing from name resolution. Use a loopback fixture for transport |
| System | `DispatcherQueue`, `Threading` | Queue results describe acceptance. Callback access needs the correct thread | Apartment, queue shutdown, reentrancy and callback lifetime |
| ApplicationModel | `DataTransfer::DataPackage`, `Package`, activation | Round-trip text on a local package view. Relate package queries to process identity | Package identity, activation kind and snapshot validity |
| UI | `ColorHelper`, `Composition`, `Input` | Extend exact channel preservation to selected value conversions. Constrain event token removal | UI thread, dispatcher, lifetime and graphics availability |
| Devices | `Enumeration::DeviceWatcher`, Bluetooth, USB | Specify legal start, stop and event sequences. Bound transfer counts | Simulated device, authorization, disconnection and pending I/O |
| Gaming | `Input::GamepadReading`, force feedback | Distinguish button masks from axis ranges. Relate timestamps only within a device session | Recorded readings, controller identity and calibration |
| Security | `Credentials::PasswordVault`, authorization replies | Track resource identity, absence and error propagation without exposing secrets | Isolated test identities and a permission model. No real credentials in tests |
| Services | `Maps::MapLocationFinder` | Conditional result shape and valid coordinates for successful replies | Deterministic recorded responses, service availability and floating-point semantics |
| Management | `Deployment::PackageManager`, update status | Track progress, cancellation and terminal result of a deployment | Disposable package state and explicit administrative permissions |
| AI | `MachineLearning::TensorFloat` | Extend tensor kind checks to relate shape product and element count on supported dense inputs | Dimension validation, overflow and device transfer. Exclude claims about inference accuracy |
| Perception | `Spatial::SpatialCoordinateSystem` | Distinguish missing transforms from a valid transformation between frames | Tracking epoch, coordinate frames, precision and missing sensor data |

## Verifying histories

Use the [stream model](streams.md) for backing-store identity, revisions,
initialized bytes and reader cursors. A Rust `&self` receiver alone cannot
establish that two queries observe the same state. Record mutations,
aliases and permissions explicitly. A failed operation can still change
state unless the API guarantees otherwise.

A successful `ReadAsync` may return an operation that later fails. The
[async model](winrt-async.md) distinguishes a cancellation request from
settlement, notification, retrieval and close. A [downstream client](../tests/consumer/src/winrt_async.rs)
constructs a history in which success wins a cancellation race. The
model does not supply a history for every async-returning declaration.
Callers must connect observed events to a particular operation lifetime.

Run the dedicated consumer audit and the Windows compile check separately.

```sh
python3 scripts/winrt_values.py --consumer
python3 scripts/winrt_values.py --cross-check
```

On a provisioned Windows client, `python scripts/winrt_values.py --native`
exercises selected concrete classes and local async providers. A Rust
provider in the fixture tests one scheduling and completion discipline.
It cannot establish how an arbitrary installed service handles races.

### Follow the defining Rust item

Foundation re-exports types from several companion crates. Follow the
defining package before attaching an external specification.

| Defining package | Items to distinguish when following a re-export |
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
distinguishes imports from system DLLs, the kernel and drivers such as
`fltmgr.sys`. The [x64 WinMD export](bindings.md) includes shared imports
from the flat Windows metadata. The pinned package lacks a separate
WDK metadata file. Missing kernel rows require independent evidence.
Classify each routine on its own requirements. For example, Microsoft's driver documentation for
[the low bit](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindleastsignificantbit)
and [the high bit](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlfindmostsignificantbit)
describes the kernel entry points. The pinned Rust projection links these
two names through `ntdll.dll`. The [WDK fixture](../runner/wdk/README.md)
executes both user-mode imports and checks the bit indices. Kernel
entry points require their own test environment.

| WDK area | Review next | Required assumptions |
| --- | --- | --- |
| System services, system information and threading | Link bitmap mutations and waits to live object histories | Pointer width, bit order, initialized storage and execution context |
| Storage, file systems and minifilters | Creation options, name lengths and callback result categories | Request lifetime, completion, cancellation and file object references |
| Registry and offline registry | Validate buffer queries against stable revisions of temporary hives | Handle kind, owned hive state and cleanup |
| Foundation, I/O and memory | Connect counted strings, mapped views and ownership transfers to observed state | Aliasing, address space, allocation policy and IRQL |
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
threading and permissions separately. The [WinRT client fixture](winrt-values.md) requires actual successful
activation and fails if prerequisites are missing.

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
