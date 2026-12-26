# Win32 handle results, scalar contracts and loans

## Which calls are covered?

In the [locked projection](windows-inventory.md), 301 Win32 free functions
convert a returned handle to a Rust `Result` by testing its `is_invalid()`
method. All 301 have a contract excluding that exact type's sentinel values
from `Ok`. They span 37 namespaces and 37 distinct handle types. This count
includes 92 earlier contracts and 209 in the groups below. Other handle
returns, raw handles in output buffers and COM interfaces fall outside this
particular family. [WinSNMP](win32-snmp.md) separately covers raw session
and list handles, variable bindings, OID comparisons and counted output.

| Feature | Added calls | Examples of additional constraints |
| --- | ---: | --- |
| `proof-handles-devices` | 19 | SetupAPI class GUID selection, open flags, scope, reserved parameters |
| `proof-handles-graphics` | 6 | DIB section offset alignment, printer information level |
| `proof-handles-network` | 23 | URL cache reserved parameters, asynchronous length bounds and invalid sockets |
| `proof-handles-security` | 7 | Store creation flags and message length representability |
| `proof-handles-services` | 47 | Event log query and subscription flags, service controller handles, desktop access |
| `proof-handles-storage` | 10 | File sharing and transaction isolation fields |
| `proof-handles-system` | 35 | Snapshot masks, thread start routines and thread-pool callbacks |
| `proof-handles-ui` | 62 | Accelerator capacity, resource version, pointer count and image type |

Enable `proof-handle-results` for all eight groups. The `handles-*`
features separately specify the [sentinel methods](handles.md) themselves.
The contracts are verification-only. A non-sentinel value alone establishes
neither successful acquisition under any chosen inputs nor ownership,
freshness, pointer validity or permission to close. In particular a null
native return can denote absence, such as a missing clipboard viewer, and
its projected error need not identify a failure of the underlying operation.

The [audit](../scripts/win32_handle_results.py) resolves each native wrapper's
actual return type, checks the complete guard against the pinned binding,
and checks the success predicate in the captured Pearlite clauses against
the [reviewed method](../scripts/check-handles.py). Mutation tests reject
weakened, inverted and type-confused guards. Run from the repository root
after the normal external contract audit.

```sh
python3 scripts/check-external.py
python3 scripts/win32_handle_results.py
python3 scripts/check-external.py --group proof-handles-network
```

The last command checks a fresh downstream Creusot consumer for the network
group. Run with `--consumer` in place of `--group proof-handles-network` to
audit every group. Translation checks attachment. Native conformance remains
a separate question.

## Evidence and contracts

- The [WinUser SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/WinUser.h#L7279-L7287)
  counts accelerator entries as a signed integer. The
  [documented range](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-createacceleratortablea)
  is 1 through 32,767. The [contract](../specs/src/windows/Win32/UI/WindowsAndMessaging/handle_results.rs)
  permits representable counts outside that range and requires failure for
  them. The [icon resource version](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-createiconfromresourceex)
  and [touch versus pen limits](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-createsyntheticpointerdevice)
  are separate input obligations.
- [CreateDIBSection](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection)
  requires DWORD alignment for an actual file mapping. With no section, the
  offset is ignored. [SetupDiGetClassDevs](https://learn.microsoft.com/windows/win32/api/setupapi/nf-setupapi-setupdigetclassdevsa)
  allows omitting a class GUID when enumerating all classes. [EvtOpenSession](https://learn.microsoft.com/windows/win32/api/winevt/nf-winevt-evtopensession)
  reserves both timeout and flags. In these contracts optional native null
  parameters generally use the canonical Rust `None`.
- [Thread creation SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/processthreadsapi.h#L194-L201)
  distinguishes a required start routine from the optional output ID. The
  client still establishes callback safety, valid lifetimes and appropriate
  process rights. [CreateTransaction](https://learn.microsoft.com/windows/win32/api/ktmw32/nf-ktmw32-createtransaction)
  reserves UOW and both isolation fields. [OpenTransactionManagerById](https://learn.microsoft.com/windows/win32/api/ktmw32/nf-ktmw32-opentransactionmanagerbyid)
  reserves its options. [CreateLogFile](https://learn.microsoft.com/windows/win32/api/clfsw32/nf-clfsw32-createlogfile)
  accepts `CREATE_NEW`, `OPEN_EXISTING` and `OPEN_ALWAYS`.
- [EvtSubscribe](https://learn.microsoft.com/windows/win32/api/winevt/nf-winevt-evtsubscribe)
  selects exactly one of callback delivery and a non-null signal event.
  The bookmark belongs to the start-after-bookmark mode. Callers must also
  arrange for valid context storage throughout callback delivery.
- [DbgHelp SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/DbgHelp.h#L141-L297)
  requires room for `MAX_PATH + 1` characters in each returned path. The
  contracts bound the address calculation in bytes and require two-byte
  alignment for wide outputs. The client must still supply the entire
  writable allocation. The [symbol search callback](https://learn.microsoft.com/windows/win32/api/dbghelp/nf-dbghelp-symfindexecutableimagew)
  may be null.
- [CreateDialogIndirectParam](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-createdialogindirectparamw)
  requires a DWORD-aligned template. [CreateToolbarEx](https://learn.microsoft.com/windows/win32/api/commctrl/nf-commctrl-createtoolbarex)
  takes the native button stride. The contracts use 20 bytes for 32-bit
  pointers and 32 bytes for 64-bit pointers and bound the whole array.

## Scalar behavior

`proof-win32-scalar` adds 31 more calls. They use independent, narrower
relations than the handle-returning functions.

| Calls | Contract | Source |
| --- | --- | --- |
| 2 | For mapped desired masks, all requested bits versus any requested bit. The empty mask distinguishes the two predicates. | [AreAllAccessesGranted](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-areallaccessesgranted), [AreAnyAccessesGranted](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-areanyaccessesgranted) |
| 5 | Treat FILETIME as two unsigned words. Fix both result halves under addition, subtraction, two's complement and multiplication modulo 2⁶⁴. | [MAPI addition](https://learn.microsoft.com/office/client-developer/outlook/mapi/ftaddft), [negation](https://learn.microsoft.com/office/client-developer/outlook/mapi/ftnegft), [ReactOS MAPI helpers](https://doxygen.reactos.org/d4/d1a/mapiutil_8h.html) |
| 8 | Map printable ASCII classes to the projected `Ok(())` or `Err` for ANSI and wide character predicates. Outside this subset the contracts leave locale-dependent answers open. | [User32](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-ischaralphanumerica) |
| 1 | Match the complete HID interface class GUID. | [HidD_GetHidGuid](https://learn.microsoft.com/windows-hardware/drivers/ddi/hidsdi/nf-hidsdi-hidd_gethidguid) |
| 15 | Canonical VARIANT_BOOL inputs map to zero, signed −1 or the destination unsigned maximum. The raw signed-byte output family succeeds exactly for representable integer inputs, and accepts both canonical Booleans. | [VARIANT](https://learn.microsoft.com/windows/win32/api/oaidl/ns-oaidl-variant), [OleAuto SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/OleAuto.h#L456-L541), [ReactOS-hosted Wine tests](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests/winetests/oleaut32/vartype.c#L418-L493) |

The [OLE contracts](../specs/src/windows/Win32/System/Ole/scalar_inputs.rs)
assume normal Automation service availability and adequate resources, as in
the [earlier conversion family](extended-com-network.md). They exclude
noncanonical Booleans. The binding exposes an untracked `PSTR` for signed
byte output. The caller must supply a writable byte. These eight contracts
describe success and overflow only. They cannot establish its contents.

## Clipboard transfers and asynchronous lookups

The [lease model](../specs/src/models/win32_lease.rs) is available under
`resource-models`. These relations operate on client-maintained histories,
using [existing generations and permission checks](resource-models.md).
Each transition requires independent evidence for the corresponding native
event. No automatic ownership or cancellation guarantee follows from an
external call alone.

1. For an ordinary non-null clipboard opening, give the opening a fresh
   generation. A [GetClipboardData](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getclipboarddata)
   loan belongs to that opening and revision. Each lock adds one credit for
   this loan. Unlock consumes a matching credit. Close and content changes
   are excluded while any credit remains.
2. [EmptyClipboard](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-emptyclipboard)
   establishes the non-null opening window as owner. Record an ordinary
   successful [SetClipboardData](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setclipboarddata)
   with `published`. This retires the client's ownership of the movable,
   unlocked global block, retaining only a loan. The model conservatively
   revokes prior loans on any mutation. It excludes delayed rendering, private
   formats and rendering callbacks.
3. For an accepted [WSAAsyncGetHostByName](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsaasyncgethostbyname)
   or sibling request, reserve the exact output slice through settlement.
   The [native SAL](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/WinSock2.h#L2640-L2647)
   gives a byte count and signed length. The asynchronous write can occur
   after the Rust call returns. Match the task, window generation, message
   and WPARAM, then unpack the low 32 bits of LPARAM. Only success bounds
   the returned size by capacity. Insufficient-space errors can report a
   larger requirement.
4. A failed [WSACancelAsyncRequest](https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsacancelasyncrequest)
   can race with a queued completion. Keep both reservations pending.
   An independently established successful cancellation or terminal reply
   retires both the task and the buffer reservation exactly once.
