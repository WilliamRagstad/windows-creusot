# COM, Automation and Winsock contracts

These 50 external specifications target Microsoft's `windows = 0.101.0`.
They add 11 preconditions and 55 postconditions. A separate Creusot 0.16
consumer translated calls to all 50 x64 Windows GNU bindings with the strict
contractless-call lint. Each caller's Coma contained the binding call and its
postcondition. Translation checks attachment. The [test generator](testability.md)
selects 34 Automation conversions for Windows tests. The remaining 16 calls
depend on COM or networking state and have no native campaign.

| Source | Functions | Scope |
| --- | ---: | --- |
| [COM initialization](../specs/src/windows/Win32/System/Com/initialize.rs) | 2 | Reserved argument, supported COINIT bits and successful HRESULTs |
| [OLE Automation](../specs/src/windows/Win32/System/Ole/automation.rs) | 34 | 26 integer conversions and 8 conversions to VARIANT_BOOL |
| [Winsock](../specs/src/windows/Win32/Networking/WinSock/winsock.rs) | 14 | 4 constructors, 2 transfers, 2 host-name queries and 6 status calls |

## COM and Automation

The [COM bindings](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Com/mod.rs#L333)
preserve HRESULT for [CoInitialize](https://learn.microsoft.com/windows/win32/api/objbase/nf-objbase-coinitialize)
and [CoInitializeEx](https://learn.microsoft.com/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex).
Both require `None` for the reserved pointer. The latter admits combinations of
the published COINIT bits 2, 4 and 8, including zero. Success is S_OK or S_FALSE.
Both require balancing CoUninitialize on the calling thread. Thread state,
reentrancy, apartment transitions and cleanup obligations remain with the caller.

The [Automation bindings](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Ole/mod.rs#L1343)
map successful HRESULTs to `Ok(output)`. The table lists the selected
[Automation conversions](https://learn.microsoft.com/windows/win32/api/_automat/)
using the naming pattern `Var{destination}From{source}`.

| Destination | Sources |
| --- | --- |
| I2 | I1, I4, I8, UI1 |
| I4 | I1, I2, I8, UI1, UI2 |
| I8 | I1, I2, UI1, UI2, UI4 |
| UI1, UI2, UI4, UI8 | Each of the other three unsigned widths |
| Bool | I1, I2, I4, I8, UI1, UI2, UI4, UI8 |

For integers, the successful result equals the input in mathematical integers.
This permits reasoning about narrowing without assuming truncation or success.
See [VarI2FromI4](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-vari2fromi4)
and [VarUI4FromUI8](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-varui4fromui8).
Boolean outputs are restricted to the two [VARIANT_BOOL encodings](https://learn.microsoft.com/openspecs/windows_protocols/ms-oaut/7b39eb24-9d39-498a-bcd8-75c38e5823d0).
Zero converts to false. Nonzero converts to true. Error values remain unspecified.

Run `cargo test --locked -p windows-creusot-test --features automation-tests --test automation`
on Windows. The [generator](../runner/codegen/automation.rs) checks the projected
signature and lowers the success branch of the original Pearlite postcondition.
Every test samples 512 integers with seed 42, including small and boundary values.
At least one conversion must succeed in each test so that an all-error
implementation cannot pass the campaign. This is a coverage check. It adds
no new assumption to the contract. The tests execute separately from
`wincheck` and do not require COM objects or apartment initialization.

Structured storage needs a separate model. The projected
[StgIsStorageFile and StgIsStorageILockBytes](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Com/StructuredStorage/mod.rs#L886)
collapse both S_OK and S_FALSE into `Ok(())`. A successful Rust result cannot
establish that the input is structured storage. PROPVARIANT operations also
need active union field and allocation ownership facts.

## Winsock

The pinned [Winsock bindings](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Networking/WinSock/mod.rs)
filter invalid results from `socket`, `WSASocketA`, `WSASocketW` and
`WSACreateEvent`. An accepted socket excludes `usize::MAX`. An accepted
event excludes zero. The two WSASocket specifications cover `None` for
the protocol information pointer.

[send](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-send)
and [recv](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-recv)
return −1 or a count within the slice capacity. The binding converts lengths
to signed 32-bit integers, so the contracts bound them before the call.
[gethostname](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-gethostname)
and [GetHostNameW](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-gethostnamew)
require a nonempty destination and guarantee a NUL in the resulting slice
when the status is zero.

The documented zero or SOCKET_ERROR status applies to
[listen](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-listen),
[shutdown](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-shutdown),
[closesocket](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-closesocket),
[setsockopt](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-setsockopt),
[WSAEventSelect](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsaeventselect)
and [WSACleanup](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsacleanup).
Callers remain responsible for Winsock startup, live handles, valid option
layouts, synchronization, asynchronous operations and resource lifetimes.
The four [byte-order functions](../specs/src/windows/Win32/Networking/WinSock/byte_order.rs) in this namespace have separate `wincheck` campaigns.
