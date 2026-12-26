# WinRT values and concrete objects

Enable one feature below, or `all-winrt-helpers` for the whole group.
The [consumer checker](../scripts/winrt_values.py) imports the original
Rust methods into a separate crate. It checks the origin of each
postcondition in Creusot's generated Coma. These are assumptions about
the Microsoft implementations in the [locked projection][windows].

## Static results

| Feature | Methods | Meaning on success |
| --- | ---: | --- |
| `winrt-ui` | [141 Colors](../specs/src/windows/UI/colors.rs) | Exact alpha, red, green and blue bytes, including zero alpha with white RGB for Transparent |
| `winrt-ui-text` | [11 FontWeights](../specs/src/windows/UI/Text/font_weights.rs) | Exact numerical Weight, including SemiLight at 350 and ExtraBlack at 950 |
| `winrt-globalization` | [162 CurrencyIdentifiers](../specs/src/windows/Globalization/currency.rs) | Exact three UTF-16 code units with no embedded or appended characters in the visible string |
| `winrt-bluetooth` | [51 appearance and conversion methods](../specs/src/windows/Devices/Bluetooth/appearance.rs) | Assigned categories and subcategories, plus expansion of a 32-bit short ID to the complete base UUID |
| `winrt-bluetooth` | [22 advertising data types](../specs/src/windows/Devices/Bluetooth/Advertisement/data_types.rs) | Assigned byte for each data type, distinguishing 16-, 32- and 128-bit service lists, solicitation and data |
| `winrt-bluetooth` | [157 GATT methods](../specs/src/windows/Devices/Bluetooth/GenericAttributeProfile/gatt.rs) | 109 service, characteristic and descriptor UUIDs, 17 ATT errors, 27 formats, SIG namespace and three 16-bit UUID conversions |

The 544 methods above constrain both result branches. The failure
branch requires a negative HRESULT. This assumes conforming Microsoft
factory activation, including a non-null factory on success and valid
interfaces on successful queries. Custom or substituted implementations
require independent justification. Class registration, permissions,
OS support and resources can still prevent an operation from succeeding.
A single successful result does not imply future availability.

The comparison uses Microsoft's [Colors][colors] and [FontWeights][weights]
tables. A separate SDK cross-check found one difference. GDI+ encodes
`DarkSeaGreen` with blue `0x8B`, while [Windows.UI][dark] specifies `0x8F`.
The contract uses the Windows.UI value. For [CurrencyIdentifiers][currency],
the spelling of the property is the modeled identifier, including historical
codes and XXX. The contract says nothing about legal tender, local support
or region-specific formatting. For Bluetooth, use the [SIG assigned
numbers][sig], Microsoft's [characteristic identifiers][gatt],
[protocol errors][errors] and [FromShortId][uuid]. The short ID occupies
the first GUID field. The other 96 bits are `0000-1000-8000-00805f9b34fb`.
The pinned Win32 ATT constant for Unsupported Group Type is 16. The
[Server 2022](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51869571681/job/160363236013)
and [Server 2025](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51869571681/job/160363235838)
WinRT getters both returned 15, the same byte as Insufficient Encryption.
The cross-version contract allows exactly these two values. Windows CI
separately requires 15 on builds 20348 and 26100 to detect any change in
observed behavior. A protocol decoder must use the assigned ATT value.
The other getters are checked against the pinned Win32 constants.

## Object relations

A successful construction can be composed with a subsequent read on the
same object. Opaque logical projections have no defining axioms. The
imported methods relate inputs and outputs to those observations. The
facts assume the supported concrete class, its documented ABI and a
valid lifetime. They do not impose an invariant on application-defined
implementations of the corresponding interfaces.

| Feature | Methods | Guaranteed relationship |
| --- | ---: | --- |
| `winrt-buffer` | [4](../specs/src/windows/Storage/Streams/buffer.rs) | [Capacity][buffer] stays fixed. Length and any successful SetLength argument fit capacity. Retained bytes require the [separate stream model](streams.md) |
| `winrt-bluetooth` | [5](../specs/src/windows/Devices/Bluetooth/values.rs) + [6](../specs/src/windows/Devices/Bluetooth/GenericAttributeProfile/presentation.rs) | [Appearance][appearance] splits into ten high and six low bits. [Presentation fields][format] round-trip, with the exponent guarantee restricted to signed bytes |
| `winrt-http` | [9](../specs/src/windows/Web/Http/method.rs) | The seven standard [HTTP methods][http] have exact uppercase names. A successful custom construction preserves an uppercase ASCII word |
| `winrt-networking` | [3](../specs/src/windows/Networking/hostname.rs) | [RawName][raw] preserves the original UTF-16 spelling. Successful comparison of equal spellings is zero. No DNS or canonicalization claims |
| `winrt-json` | [17](../specs/src/windows/Data/Json/scalars.rs) | Concrete [JSON values][json] have stable tags. Boolean and string payloads round-trip. Parsing constrains complete literals and the [TryParse][parse] output. Null and Boolean serialization is exact |
| `winrt-ml` | [31](../specs/src/windows/AI/MachineLearning/kinds.rs) | The [feature kind][kind] of 18 concrete descriptors and values and the [element kind][tensor] of 13 concrete tensors |

Object methods use the same conforming-provider assumption. In
particular, constructors and non-null object getters must return a live
interface on success. A null result on a successful ABI call would
instead be represented by an empty error in the Rust projection.
TryParse returning true requires a populated output. For the selected
complete literals a normal return must report success. Single unmatched
brackets and braces cannot be reported as successfully parsed values.
[Server 2025 returned false with a populated JsonValue output](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51869939282/job/160364462514)
for a closing bracket. The binding clears the previous reference before
the native call. A native implementation may then write a new object.
On false or a failed HRESULT the client must ignore the output. The model omits numeric precision, object ordering and
mutable collections. For temporal state use the [async](winrt-async.md)
and [stream](streams.md) protocols.

These 75 object methods and 544 static methods join the three earlier
[GuidHelper and ColorHelper contracts](beyond-win32.md). The latter
retain their original conditional guarantees.

## UI Automation getters

Use `winrt-uiautomation` for the two [host getters](../specs/src/windows/UI/UIAutomation/host.rs)
and the [threading getter](../specs/src/windows/UI/UIAutomation/Core/threading.rs).
The locked bindings return a plain Boolean. The generated Rust code
debug-asserts a zero HRESULT and returns the output slot directly. The
[model](../specs/src/models/uiautomation.rs) requires an independently
established `Some` observation for a live, conforming provider with a
stable property over this interface lifetime. Its getter must return
S_OK and initialize the Boolean. Unknown or unavailable observations
are `None` and fail the precondition. A disconnected provider, changing
policy or arbitrary custom implementation has no automatic witness.

| Getter | Typed observation | Result |
| --- | --- | --- |
| [AutomationConnection.IsRemoteSystem][connection] | `connection_host` identifies where the connected provider runs | False for `LocalNative`, true for `Container` and `Network` |
| [AutomationElement.IsRemoteSystem][element] | `element_host` identifies the element's provider host | The same classification, including containers on the user's own machine |
| [IsComThreadingRequired][threading] | `policy` records the connection-bound provider's threading requirement | True for `IntroducingApartment`, false for `NoComRequirement` |

For a provider requiring COM threading, the relevant apartment evaluates
the remote operation that first introduces the object. The getter grants
no right to invoke it from the caller's current thread. The two host
observations are independent unless the client establishes the connection
between the element and the provider.

The [audit](../scripts/winrt_values.py) checks all three binding bodies,
the typed interpretation of each alternative and downstream consumers
with concrete witnesses. This check uses no live UI Automation provider.

## Error and string bridges

The fourteen defining-item contracts are outside the 671-module census.

* [`winrt-error`](../specs/src/models/winrt_error.rs) uses the actual
  [windows-result representation][result]. HRESULT zero and the reserved
  big-endian word `0x535F4F4B` both read back as zero. Cloning and converting
  to HRESULT preserve the observed code. No claims are made about thread
  error information or the text of the diagnostic.
* [`winrt-string`](../specs/src/models/winrt_string.rs) models the public
  [HSTRING slice][strings] as UTF-16 units. The trailing storage terminator
  is excluded. Empty strings, embedded zeros and unpaired surrogates
  survive from_wide. The three Rust-string conversions use a contiguous
  offset witness with one unit per BMP scalar or a surrogate pair per
  supplementary scalar. Allocation checks use the length argument passed
  to [the header allocator][header], which is the original UTF-8 byte count
  for Rust strings. Successful allocation still depends on available memory.
  For comparisons use the exposed slice. Creusot 0.16's generic comparison
  contracts require a DeepModel implementation on the original type.

## Reproduce the checks

Run `cargo fetch --locked` in the workspace first. Each mode uses a new
temporary consumer. Use the same Creusot toolchain and environment as
[scripts/check-consumer.sh](../scripts/check-consumer.sh) for translation.

```sh
python3 scripts/winrt_values.py
python3 scripts/winrt_values.py --portable
python3 scripts/winrt_values.py --consumer
python3 scripts/winrt_values.py --cross-check
```

The first command audits the exact static adapters and UI Automation
getters against the locked bindings. The portable mode runs the pinned Error and
HSTRING implementations without Windows. Consumer mode checks imported
clauses for every dedicated WinRT method plus the 14 bridge calls. Cross-check
compiles the Windows campaign for x86_64-pc-windows-gnu.

On a supported, fully provisioned Windows client run
`python scripts/winrt_values.py --native`. The process initializes an MTA.
All 544 static calls must return successfully. The checker interprets
their selected clauses, checks every component and varies the four short
ID conversions over five inputs each. It also exercises local object and
async fixtures. Missing activation or a service error fails the campaign.
No network request, model inference, hardware connection or disk transfer
is part of the test. The ML classes have only translation checks here.
Cross-compilation gives no native conformance evidence.

[windows]: https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows
[colors]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.colors
[dark]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.colors.darkseagreen
[weights]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.text.fontweights
[currency]: https://learn.microsoft.com/en-us/uwp/api/windows.globalization.currencyidentifiers
[sig]: https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/Assigned_Numbers/out/en/index-en.html
[gatt]: https://learn.microsoft.com/en-us/uwp/api/windows.devices.bluetooth.genericattributeprofile.gattcharacteristicuuids
[errors]: https://learn.microsoft.com/en-us/uwp/api/windows.devices.bluetooth.genericattributeprofile.gattprotocolerror
[uuid]: https://learn.microsoft.com/en-us/uwp/api/windows.devices.bluetooth.bluetoothuuidhelper.fromshortid
[buffer]: https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.buffer
[appearance]: https://learn.microsoft.com/en-us/uwp/api/windows.devices.bluetooth.bluetoothleappearance
[format]: https://learn.microsoft.com/en-us/uwp/api/windows.devices.bluetooth.genericattributeprofile.gattpresentationformat.fromparts
[http]: https://learn.microsoft.com/en-us/uwp/api/windows.web.http.httpmethod
[raw]: https://learn.microsoft.com/en-us/uwp/api/windows.networking.hostname.rawname
[json]: https://learn.microsoft.com/en-us/uwp/api/windows.data.json.jsonvalue
[parse]: https://learn.microsoft.com/en-us/uwp/api/windows.data.json.jsonvalue.tryparse
[kind]: https://learn.microsoft.com/en-us/uwp/api/windows.ai.machinelearning.learningmodelfeaturekind
[tensor]: https://learn.microsoft.com/en-us/uwp/api/windows.ai.machinelearning.tensorkind
[result]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/result/src/error.rs
[strings]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/strings/src/hstring.rs
[header]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/strings/src/hstring_header.rs

[connection]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.uiautomation.automationconnection.isremotesystem?view=winrt-26100
[element]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.uiautomation.automationelement.isremotesystem?view=winrt-26100
[threading]: https://learn.microsoft.com/en-us/uwp/api/windows.ui.uiautomation.core.icoreautomationconnectionboundobjectprovider.iscomthreadingrequired?view=winrt-28000
