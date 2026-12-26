# DFS and Cabinet projection contracts

The two Storage profiles cover 32 free functions in windows 0.101.0.
`scripts/projection_storage.py` checks the module, symbol, import library,
calling convention, parameter conversions and return forwarding. The
binding census test independently pins the complete public signatures.

## Distributed File System

All 22 DFS wrappers return a `NET_API_STATUS`. Microsoft documents zero for
success and a system error on failure, for example on
[NetDfsRemove](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsremove)
and [NetDfsGetSecurity](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsgetsecurity).
[System error codes reserve bit 29](https://learn.microsoft.com/windows/win32/api/errhandlingapi/nf-errhandlingapi-getlasterror)
for applications. Each result therefore has that bit clear. This leaves
all other bits open, including status codes unknown to this SDK. The
contract assumes standard Windows system status reporting.

The 80 preconditions select these call domains.

- [Add](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsadd),
  [move](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsmove)
  and [root removal](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsremoveroottarget)
  use operation-specific flags. Reserved options accept zero or a bound
  `None` that forwards zero. [Root creation](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsaddroottarget)
  selects versions 0, 1 or 2. Selecting the correct version and flags for
  the namespace remains a caller obligation.
- [Enumeration](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsenum)
  uses a positive preferred length and distinct output and resume cells.
  The preferred length gives no upper bound on the actual allocation.
  [GetInfo](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsgetinfo)
  and [GetClientInfo](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfsgetclientinfo)
  have different supported levels. Returned pointer slots use eight-byte
  alignment and extent, an intentionally stricter domain on 32-bit systems.
  Any allocated network buffers still require appropriate release.
- [SetInfo](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfssetinfo)
  and [SetClientInfo](https://learn.microsoft.com/windows/win32/api/lmdfs/nf-lmdfs-netdfssetclientinfo)
  select only state and timeout updates, each represented by one DWORD.
  Security calls select combinations of the four low
  [SECURITY_INFORMATION](https://learn.microsoft.com/windows/win32/secauthz/security-information)
  bits. Setters check a 20-byte minimum descriptor extent. This cannot
  validate a descriptor's format, nested data or permissions.

## Cabinets

The ten FCI and FDI contracts supply 48 input clauses. They require non-null
existing contexts and explicitly supplied callbacks, except the unused
[FDICopy](https://learn.microsoft.com/windows/win32/api/fdi/nf-fdi-fdicopy)
decrypt callback, which must be absent. Its flags are zero.
[FCIAddFile](https://learn.microsoft.com/windows/win32/api/fci/nf-fci-fciaddfile)
selects uncompressed or MSZIP data.
[FDICreate](https://learn.microsoft.com/windows/win32/api/fdi/nf-fdi-fdicreate)
selects the recommended `cpuUNKNOWN`.
[FCICreate](https://learn.microsoft.com/windows/win32/api/fci/nf-fci-fcicreate)
uses separate ERF and CCAB objects. Their C layouts in this binding occupy
12 and 804 bytes. The optional [FDIIsCabinet](https://learn.microsoft.com/windows/win32/api/fdi/nf-fdi-fdiiscabinet)
information record occupies 24 bytes.

No clause assumes a canonical nonzero BOOL, successful context creation
or correct callbacks. Address arithmetic cannot establish allocation
liveness, initialized inputs, writable outputs, context ownership or path
validity. Generic string arguments are opaque to these rules.

## Verification

Run `python3 -B scripts/test_projection_storage.py`. Set `WINDOWS_CRATE` to
the windows 0.101.0 package root to include all 32 binding checks.
