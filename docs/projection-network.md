# MADCAP, NetBIOS and Windows Network Virtualization

[Network rules](../scripts/projection_network.py) apply to direct imports in three
`Win32_NetworkManagement` namespaces. Each rule checks the feature, DLL, system
ABI, symbol, public and native signatures, and actual argument forwarding,
including the `bool` conversion for scope queries.

The proof domain uses separate, aligned descriptor cells. For each present
cell the exclusive end address must fit within one past `usize::MAX`. Sizes use
the projected type on the verification target, which matters for `NCB` and
records containing pointers. Disjointness is a conservative caller restriction.
These arithmetic checks leave allocation, access rights, initialized fields,
nested buffers, asynchronous lifetime and ownership to the caller.

## Multicast

- [McastApiStartup](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastapistartup)
  needs a version cell. A zero value in the cell requests negotiation.
  [McastApiCleanup](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/api/madcapcl/nf-madcapcl-mcastapicleanup)
  requires prior successful startup. This parameterless void call remains
  unmodeled because the rules have no observation of process lifecycle state.
- [McastEnumerateScopes](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastenumeratescopes)
  permits a null list for a size query. Length in bytes and count in entries
  occupy separate cells. A null-list query excludes the undersized-buffer
  status `ERROR_MORE_DATA` (234) while allowing failures such as
  `ERROR_NOT_READY`. A supplied list must have address space for at least one
  entry. The actual buffer length resides behind a raw pointer.
- [McastGenUID](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastgenuid)
  needs a [UID descriptor](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/ns-madcapcl-mcast_client_uid).
  The caller must separately supply space for `MCAST_CLIENT_ID_LEN` bytes of ID.
- [Request](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastrequestaddress),
  [renew](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastrenewaddress),
  [release](https://learn.microsoft.com/en-us/windows/win32/api/madcapcl/nf-madcapcl-mcastreleaseaddress)
  and enumeration accept [AF_INET (2) or AF_INET6 (23)](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-socket).
  Scope provenance, ID uniqueness and continuity, response buffer capacity and
  lease transitions remain external obligations.

## NetBIOS and WNV

[Netbios](https://learn.microsoft.com/en-us/windows/win32/api/nb30/nf-nb30-netbios)
requires a network control block. Zero can mean that an asynchronous command
is pending. The contract does not infer completion. Microsoft documents this
legacy entry point as unsupported starting with Windows Vista and Server 2008.

[WnvOpen](https://learn.microsoft.com/en-us/windows/win32/api/wnvapi/nf-wnvapi-wnvopen)
returns null on failure or a driver object handle for
[CloseHandle](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle)
on success. Both exclude the all-ones sentinel.
[WnvRequestNotification](https://learn.microsoft.com/en-us/windows/win32/api/wnvapi/nf-wnvapi-wnvrequestnotification)
requires a non-null handle distinct from that sentinel, a notification
descriptor and a byte-count cell. A null `OVERLAPPED` selects synchronous
operation. The caller must ensure handle provenance, header validity,
capacity and pending-request lifetime. No closed status set is assumed.

## Check the bindings

Set `WINDOWS_NETWORK_RS` to the pinned crate's
`src/Windows/Win32/NetworkManagement` directory to include the binding and
constant audit. Without that variable the portable controls still run.

```sh
python3 -B -m unittest discover -s scripts -p 'test_projection_network.py'
```
