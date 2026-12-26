"""MADCAP, NetBIOS and WNV direct imports. See docs/projection-network.md."""

from itertools import combinations

MULTICAST = "Win32_NetworkManagement_Multicast"
NETBIOS = "Win32_NetworkManagement_NetBios"
WNV = "Win32_NetworkManagement_WindowsNetworkVirtualization"
GATES = {MULTICAST: "dhcpcsvc.dll", NETBIOS: "netapi32.dll", WNV: "wnvapi.dll"}

HANDLE = "super::super::Foundation::HANDLE"
OVERLAPPED = "super::super::System::IO::OVERLAPPED"
LEASE = "addrfamily: u16, prequestid: *mut MCAST_CLIENT_UID, "
# Match public and native signatures, including the sole bool conversion.
IMPORTS = {
    "McastApiStartup": (MULTICAST, "version: *mut u32", "u32"),
    "McastEnumerateScopes": (MULTICAST, "addrfamily: u16, requery: bool, pscopelist: *mut MCAST_SCOPE_ENTRY, "
                             "pscopelen: *mut u32, pscopecount: *mut u32", "u32"),
    "McastGenUID": (MULTICAST, "prequestid: *mut MCAST_CLIENT_UID", "u32"),
    "McastRequestAddress": (MULTICAST, LEASE + "pscopectx: *mut MCAST_SCOPE_CTX, "
                            "paddrrequest: *mut MCAST_LEASE_REQUEST, paddrresponse: *mut MCAST_LEASE_RESPONSE", "u32"),
    "McastReleaseAddress": (MULTICAST, LEASE + "preleaserequest: *mut MCAST_LEASE_REQUEST", "u32"),
    "McastRenewAddress": (MULTICAST, LEASE + "prenewrequest: *mut MCAST_LEASE_REQUEST, "
                          "prenewresponse: *mut MCAST_LEASE_RESPONSE", "u32"),
    "Netbios": (NETBIOS, "pncb: *mut NCB", "u8"),
    "WnvOpen": (WNV, "", HANDLE),
    "WnvRequestNotification": (WNV, f"wnvhandle: {HANDLE}, notificationparam: *mut WNV_NOTIFICATION_PARAM, "
                               f"overlapped: *mut {OVERLAPPED}, bytestransferred: *mut u32", "u32"),
}


def direct(gate, signature, body):
    sig = " ".join(signature.split())
    name = sig.removeprefix("unsafe fn ").partition("(")[0]
    if name not in IMPORTS:
        return None
    expected_gate, args, result = IMPORTS[name]
    if gate != expected_gate or sig != f"unsafe fn {name}({args}) -> {result}":
        return None
    params = dict(pair.split(": ") for pair in args.split(", ")) if args else {}
    forwarded = [k + (" as _" if ty.startswith("*mut ") else ".into()" if ty == "bool" else "")
                 for k, ty in params.items()]
    abi = args.replace(": bool", ": windows_core::BOOL")
    expected = (f'windows_core::link!("{GATES[gate]}" "system" fn {name}({abi}) -> {result}); '
                f'unsafe {{ {name}({", ".join(forwarded)}) }}')
    if " ".join(body.split()).replace(" : ", ": ") != expected:
        return None
    return name, params


def clauses(gate, signature, body):
    matched = direct(gate, signature, body)
    if not matched:
        return [], []
    name, params = matched
    pre, post = [], []
    if "addrfamily" in params:
        pre.append("addrfamily@ == 2 || addrfamily@ == 23")  # AF_INET, AF_INET6
    if name == "McastEnumerateScopes":
        # ERROR_MORE_DATA requires a supplied, undersized buffer. Size queries
        # can still fail for unrelated reasons such as ERROR_NOT_READY.
        post.append("pscopelist.is_null_logic() ==> result@ != 234")
    if name == "WnvOpen":
        # The failure sentinel is NULL. A closeable driver handle cannot be -1.
        post.append("result.0.addr_logic()@ != usize::MAX@")
    if name == "WnvRequestNotification":
        pre.append("!wnvhandle.0.is_null_logic() && wnvhandle.0.addr_logic()@ != usize::MAX@")

    # Restrict calls to distinct, naturally aligned descriptor cells. No
    # claims about dereferenceability, contents, nested buffers or completion.
    optional = {"pscopelist", "overlapped"}
    ends = {}
    for arg, ty in params.items():
        if not ty.startswith("*mut "):
            continue
        target = ty.removeprefix("*mut ").replace("super::super::", "windows::Win32::")
        size = "4" if target == "u32" else f"creusot_std::std::mem::size_of_logic::<{target}>()"
        ends[arg] = f"{arg}.addr_logic()@ + {size}"
        cell = f"{arg}.is_aligned_logic() && {ends[arg]} <= usize::MAX@ + 1"
        null = f"{arg}.is_null_logic()"
        pre.append(f"{null} || ({cell})" if arg in optional else f"!{null} && {cell}")
    for a, b in combinations(ends, 2):
        absent = [f"{p}.is_null_logic()" for p in (a, b) if p in optional]
        pre.append(" || ".join(absent + [f"{ends[a]} <= {b}.addr_logic()@", f"{ends[b]} <= {a}.addr_logic()@"]))
    return pre, post
