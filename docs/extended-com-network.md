# COM, Automation and Winsock contracts

These 71 external specifications target Microsoft's `windows = 0.101.0`.
They add 11 preconditions and 84 postconditions. A separate Creusot 0.16
consumer translated calls to all 71 x64 Windows GNU bindings with the strict
contractless-call lint. Each caller's Coma contained the binding call and its
postcondition. Translation checks attachment. The [test generator](testability.md)
selects 55 Automation conversions for Windows tests. The [native runner](native-runner.md)
also checks address conversions and Winsock state in independent scenarios.
COM activation and operations that depend on a live network need their own fixtures.

| Source | Functions | Scope |
| --- | ---: | --- |
| [COM initialization](../specs/src/windows/Win32/System/Com/initialize.rs) | 2 | Reserved argument, supported COINIT bits and successful HRESULTs |
| [OLE Automation](../specs/src/windows/Win32/System/Ole/automation.rs) | 55 | 47 integer conversions and 8 conversions to VARIANT_BOOL |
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
| I2 | I1, I4, I8, UI1, UI2, UI4, UI8 |
| I4 | I1, I2, I8, UI1, UI2, UI4, UI8 |
| I8 | I1, I2, UI1, UI2, UI4, UI8 |
| UI1, UI2, UI4 | All four signed widths and each of the other three unsigned widths |
| UI8 | I1, I2, I8, UI1, UI2, UI4 |
| Bool | I1, I2, I4, I8, UI1, UI2, UI4, UI8 |

For direct, by-value integers the contract requires success exactly when
the input is representable. Equality in the mathematical integers rules out
truncation, saturation and wrapping. The error branch permits only out-of-range
inputs. Its internal HRESULT is unconstrained. See
[VarI2FromI4](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-vari2fromi4)
and [VarUI4FromUI8](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-varui4fromui8).
The eight [Boolean conversions](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-varboolfromui4)
require success with `VARIANT_FALSE` for zero and `VARIANT_TRUE` otherwise.
These assumptions cover ordinary calls to the typed scalar routines with
binding-supplied output storage. They exclude variant dispatch, pointer
outputs such as the projected `VarI1FromI2` and resource exhaustion.
For example, [Microsoft lists `E_OUTOFMEMORY` for `VarI2FromI4`](https://learn.microsoft.com/windows/win32/api/oleauto/nf-oleauto-vari2fromi4#return-value).
The strict range rule assumes the underlying Automation service is available
and has sufficient resources. Creusot imports this assumption for every call
with these specs enabled. Do not rely on it for low-memory recovery proofs.

The [SDK and sample index](sal.md) links the 55 native output parameters
and 54 matching ReactOS-hosted Wine test blocks. The samples inform the
range rules. They do not prove all values. Run
`cargo test --locked -p windows-creusot-test --features automation-tests --test automation`
on Windows. The [generator](../runner/codegen/automation.rs) lowers both
arms of each Pearlite match. Each test tries signed and unsigned boundaries
and neighbors before 512 seeded property cases. Both outcomes must be observed
when the destination range excludes some inputs. The tests execute separately
from `wincheck` and do not require COM objects or apartment initialization.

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

The explicit `INVALID_SOCKET` sentinel forces failure on operations that
need a socket. A stale numeric descriptor could already have been reused.
The [pinned tests](reactos.md) also show why the option contracts exempt
`SOL_SOCKET/SO_OPENTYPE`. This option can operate on thread state without
a socket. For `recv`, combining `MSG_WAITALL` with `MSG_OOB` or `MSG_PEEK`
requires failure. These facts do not recover last-error codes.
