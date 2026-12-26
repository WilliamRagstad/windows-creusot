# WinSNMP sessions, output descriptors and variable bindings

The `proof-win32-snmp` feature attaches 51 external contracts under
`windows::Win32::NetworkManagement::Snmp`. The [WinSNMP contracts](../specs/src/windows/Win32/NetworkManagement/Snmp/winsnmp.rs)
cover 47 calls. [Four utility comparisons](../specs/src/windows/Win32/NetworkManagement/Snmp/utility.rs)
also cover reflexivity on native packed objects. These contracts assume the
API is present. Microsoft documents [limited future availability](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpstartup)
for this component.

## Return values

[WinSnmp.h](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/WinSnmp.h#L198-L201)
defines `SNMPAPI_STATUS` as a 32-bit unsigned integer. Each operation determines
the meaning of that integer. The [regression tests](../scripts/test_win32_snmp.py)
distinguish status codes, counts, positions and handles.

| Calls | Native result | Covered behavior |
| ---: | --- | --- |
| 31 | Success or failure | Zero or one, with additional failure implications for invalid modes, indices and selected null handles. |
| 8 | Raw handle | Session, PDU, entity, context or list creation. Zero reports failure. The contracts reject specific invalid combinations on success. |
| 2 | Serialized string length | [SnmpEntityToStr](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpentitytostr) and [SnmpOidToStr](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpoidtostr) count the trailing NUL. The contracts bound the length by capacity and place the terminator at the exact final byte on success. |
| 2 | OID length | [SnmpOidCopy](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpoidcopy) and [SnmpStrToOid](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpstrtooid) count up to 128 components. |
| 2 | Binding count or position | [SnmpCountVbl](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpcountvbl) may return zero for an empty list. [SnmpSetVb](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpsetvb) appends at index zero. A successful update returns the requested one-based index. |
| 2 | Message length | [SnmpEncodeMsg](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpencodemsg) returns bytes in a newly allocated descriptor. [SnmpDecodeMsg](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpdecodemsg) can consume a prefix. Raw calls expose invalid-session failure. The resource relations additionally model the byte counts. |
| 4 | Signed comparison | A [descriptor](https://learn.microsoft.com/windows/win32/api/snmp/nf-snmp-snmputiloidncmp) compared with itself gives zero. The predicates constrain the native four-byte packing and the address span on 32-bit and 64-bit targets. |

[SnmpCreateSession](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpcreatesession)
admits callback delivery without a window. A caller selecting window delivery
must supply a valid window for success. For [SnmpGetPduData](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpgetpdudata),
the contract permits omitted fields and checks alignment, span and separation
of the requested output slots. For policy/actual timeout or retry queries,
the supported subset requests at least one result and uses distinct outputs.
Other input restrictions include conventional 16-bit ports, a canonical
empty list with both initial pointers null, and [supported PDU types](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpcreatepdu).
Pointer checks are necessary conditions. The client must establish provenance,
read and write permissions, lifetimes, initialized nested data and protocol
state separately.

## Working with a client history

Enable `resource-models` for the [WinSNMP relations](../specs/src/models/snmp.rs).
A client must independently establish the observed successful operations,
actual pointed-to data and identities in its [resource ledger](resource-models.md).

1. `compared` relates the sign written by [SnmpOidCompare](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpoidcompare)
   to lexicographic order of the requested prefixes. A zero limit selects
   the complete OIDs. A nonzero limit below 128 selects at most that many
   components of each.
2. `Descriptor` records a nonempty WinSNMP-owned allocation. The OID syntax
   counts 32-bit components. Octet strings count bytes. Match the original
   syntax and allocation generation at [SnmpFreeDescriptor](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpfreedescriptor)
   and retire only that generation. Such output storage can also arise from
   a successful [SnmpGetVb](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpgetvb).
3. `Bindings<T>` associates a list with a live session. It models empty and
   singleton creation, independent copies, lookup, append, update, deletion
   and release. A missing name on update retains the existing name.
   [Deleting the last entry](https://learn.microsoft.com/windows/win32/api/winsnmp/nf-winsnmp-snmpdeletevb)
   leaves an empty live list. Only a separate `SnmpFreeVbl` retires the list
   in this history. Other session teardown paths are outside these relations.

The model includes four verification obligations for append position,
last-entry deletion and single release of a descriptor or list. External
contracts leave allocation contents behind raw pointers to those separate
relations. `SnmpGetLastError`, `SnmpListenEx`, management calls and remaining
legacy utilities have no contract in this group.
