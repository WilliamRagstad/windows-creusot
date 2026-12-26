"""Nonvolatile memory and System Restore. See docs/projection-recovery.md."""

NV = "Win32_System_Memory_NonVolatile"
SR = "Win32_System_Restore"
GATES = {NV, SR}
TOKEN = "nvtoken: *const core::ffi::c_void"
DEST = "nvdestination: *mut core::ffi::c_void"
BUFFER = "nvbuffer: *const core::ffi::c_void"
PARAMETERS = {
    "RtlDrainNonVolatileFlush": TOKEN,
    "RtlFreeNonVolatileToken": TOKEN,
    "RtlGetNonVolatileToken": f"{BUFFER}, size: usize, nvtoken: *mut *mut core::ffi::c_void",
    "RtlFillNonVolatileMemory": f"{TOKEN}, {DEST}, size: usize, value: u8, flags: u32",
    "RtlWriteNonVolatileMemory": f"{TOKEN}, {DEST}, source: *const core::ffi::c_void, size: usize, flags: u32",
    "RtlFlushNonVolatileMemory": f"{TOKEN}, {BUFFER}, size: usize, flags: u32",
    "RtlFlushNonVolatileMemoryRanges": f"{TOKEN}, nvranges: &[NV_MEMORY_RANGE], flags: u32",
    "SRSetRestorePointA": "prestoreptspec: *const RESTOREPOINTINFOA, psmgrstatus: *mut STATEMGRSTATUS",
    "SRSetRestorePointW": "prestoreptspec: *const RESTOREPOINTINFOW, psmgrstatus: *mut STATEMGRSTATUS",
    "SRRemoveRestorePoint": "dwrpnum: u32",
}


def binding(name):
    """Match the complete pinned wrapper, including the slice-to-array lowering."""
    gate = SR if name.startswith("SR") else NV
    dll = ("srclient.dll" if name == "SRRemoveRestorePoint" else "sfc.dll") if gate == SR else "ntdll.dll"
    result = "windows_core::BOOL" if name.startswith("SRSet") else "u32"
    params = PARAMETERS[name]
    native, actual = [], []
    for arg in params.split(", "):
        key, ty = arg.split(": ")
        if ty == "&[NV_MEMORY_RANGE]":
            native.extend(["nvranges : *const NV_MEMORY_RANGE", "numranges : usize"])
            actual.extend(["core::mem::transmute(nvranges.as_ptr())", "nvranges.len().try_into().unwrap()"])
        else:
            native.append(f"{key} : {ty}")
            actual.append(key + (" as _" if ty.startswith("*mut ") else ""))
    link = f'windows_core::link!("{dll}" "system" fn {name}({", ".join(native)}) -> {result});'
    call = f'unsafe {{ {name}({", ".join(actual)}) }}'
    return gate, f"unsafe fn {name}({params}) -> {result}", f"{link} {call}"


BINDINGS = {binding(name): name for name in PARAMETERS}


def span(ptr, count):
    return f"!{ptr}.is_null_logic() && {ptr}.addr_logic()@ + {count} <= usize::MAX@ + 1"


def disjoint(a, n, b, m):
    return (f"{a}.addr_logic()@ + {n} <= {b}.addr_logic()@ || "
            f"{b}.addr_logic()@ + {m} <= {a}.addr_logic()@")


def clauses(gate, signature, body):
    name = BINDINGS.get((gate, signature, " ".join(body.split())))
    if not name:
        return [], []
    if name == "SRRemoveRestorePoint":
        # Exclude the zero used when initiating a new restore point.
        # The API explicitly allows additional internal error codes.
        return ["dwrpnum@ > 0"], []
    if gate == SR:
        # Packed structures, including the full fixed-size description.
        size = 80 if name.endswith("A") else 528
        return [span("prestoreptspec", size), span("psmgrstatus", 12),
                disjoint("prestoreptspec", size, "psmgrstatus", 12)], []

    # The DDI describes NTSTATUS. winnt.h and windows-rs expose its u32 bits.
    statuses = [0, 0xC000000D]  # SUCCESS, INVALID_PARAMETER
    pre = []
    if name == "RtlGetNonVolatileToken":
        statuses.extend([0xC0000004, 0xC0000022])  # INFO_LENGTH_MISMATCH, ACCESS_DENIED
        pre.extend([span("nvbuffer", "size@"), span("nvtoken", 8), "nvtoken.is_aligned_logic()",
                    disjoint("nvbuffer", "size@", "nvtoken", 8)])
    else:
        pre.append("!nvtoken.is_null_logic()")
        if name == "RtlFreeNonVolatileToken":
            pre.append("nvtoken.addr_logic()@ != usize::MAX@")
        elif name.startswith("RtlFlush"):
            pre.append("flags@ <= 1")
            if name.endswith("Ranges"):
                pre.append("forall<i: Int> 0 <= i && i < nvranges@.len() ==> (" +
                           span("nvranges@[i].BaseAddress", "nvranges@[i].Length@") + ")")
            else:
                pre.append(span("nvbuffer", "size@"))
        elif name in {"RtlWriteNonVolatileMemory", "RtlFillNonVolatileMemory"}:
            pre.append(span("nvdestination", "size@"))
            if name == "RtlWriteNonVolatileMemory":
                pre.extend([span("source", "size@"), disjoint("source", "size@", "nvdestination", "size@"),
                            "flags@ <= 3 || flags@ == 257"])
            else:
                pre.append("(1 <= flags@ && flags@ <= 3) || flags@ == 257")
    return pre, [" || ".join(f"result@ == {code}" for code in statuses)]
