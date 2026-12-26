"""Input profiles for cabinet contexts and DFS, plus DFS system status."""

import re

DFS = "Win32_Storage_DistributedFileSystem"
CAB = "Win32_Storage_Cabinets"
GATES = {DFS, CAB}
_DLL = {DFS: '"netapi32.dll" "system"', CAB: '"cabinet.dll" "C"'}
# A successful NET_API_STATUS is zero. System errors reserve bit 29.
_SYSTEM = "result@ / 536870912 % 2 == 0"
_RESERVED = "match flags { Some(v) => v@ == 0, None => true }"
_RULES = {
    "Add": ["flags@ <= 2"],
    "AddFtRoot": ["flags@ == 0"],
    "AddStdRoot": ["flags@ == 0"],
    "AddRootTarget": ["flags@ == 0", "majorversion@ <= 2"],
    "Remove": [],
    "RemoveFtRoot": [_RESERVED],
    "RemoveFtRootForced": [_RESERVED],
    "RemoveStdRoot": [_RESERVED],
    "RemoveRootTarget": ["flags@ == 0 || flags@ == 0x80000000"],
    "Move": ["flags@ <= 1"],
    "Enum": ["(1 <= level@ && level@ <= 6) || level@ == 8 || level@ == 9 || "
             "level@ == 200 || level@ == 300", "prefmaxlen@ > 0"],
    "GetClientInfo": ["1 <= level@ && level@ <= 4"],
    "GetInfo": ["(1 <= level@ && level@ <= 9) || level@ == 50 || level@ == 100 || level@ == 150"],
    # Limit writes to DFS_INFO_101 and DFS_INFO_102, each one DWORD.
    "SetClientInfo": ["level@ == 101 || level@ == 102"],
    "SetInfo": ["level@ == 101 || level@ == 102"],
    "GetSupportedNamespaceVersion": ["0 <= origin.0@ && origin.0@ <= 2"],
}
for container in ("", "FtContainer", "StdContainer"):
    for verb in ("Get", "Set"):
        _RULES[verb + container + "Security"] = ["1 <= securityinformation@ && securityinformation@ <= 15"]

_CABINET = {
    "FCIAddFile", "FCICreate", "FCIDestroy", "FCIFlushCabinet", "FCIFlushFolder",
    "FDICopy", "FDICreate", "FDIDestroy", "FDIIsCabinet", "FDITruncateCabinet",
}


def _cell(var, size, align=4):
    return [f"!{var}.is_null_logic()", f"{var}.addr_logic()@ % {align} == 0",
            f"{var}.addr_logic()@ + {size} <= usize::MAX@ + 1"]


def _separate(a, n, b, m):
    return f"{a}.addr_logic()@ + {n} <= {b}.addr_logic()@ || {b}.addr_logic()@ + {m} <= {a}.addr_logic()@"


def _dfs(op):
    pre = _RULES[op].copy()
    # Reserve eight bytes for returned pointers, including on 32-bit targets.
    if op in ("Enum", "GetInfo", "GetClientInfo"):
        pre += _cell("buffer", 8, 8)
    if op == "Enum":
        pre += _cell("entriesread", 4) + _cell("resumehandle", 4)
        pre += [_separate("buffer", 8, p, 4) for p in ("entriesread", "resumehandle")]
        pre.append(_separate("entriesread", 4, "resumehandle", 4))
    if op == "GetSupportedNamespaceVersion":
        pre += _cell("ppversioninfo", 8, 8)
    if op in ("SetInfo", "SetClientInfo"):
        pre += _cell("buffer", 4)
    if op.endswith("Security"):
        if op.startswith("Get"):
            pre += _cell("ppsecuritydescriptor", 8, 8) + _cell("lpcbsecuritydescriptor", 4)
            pre.append(_separate("ppsecuritydescriptor", 8, "lpcbsecuritydescriptor", 4))
        else:
            pre += _cell("psecuritydescriptor.0", 20)
    return pre, [_SYSTEM]


def _cabinet(name, params):
    pre = []
    for arg, ty in params:
        if ty.startswith("PFN"):
            present = "false" if ty == "PFNFDIDECRYPT" else "true"
            absent = "true" if ty == "PFNFDIDECRYPT" else "false"
            pre.append(f"match {arg} {{ Some(_) => {present}, None => {absent} }}")
    if name.endswith("Create"):
        pre += _cell("perf", 12)
    else:
        pre.append("!hfci.is_null_logic()" if name.startswith("FCI") else "!hfdi.is_null_logic()")
    if name == "FCICreate":
        pre += _cell("pccab", 804) + [_separate("perf", 12, "pccab", 804)]
    if name == "FDICreate":
        pre.append("cputype.0@ == -1")
    if name == "FCIAddFile":
        pre.append("typecompress@ == 0 || typecompress@ == 1")
    if name == "FDICopy":
        pre.append("flags@ == 0")
    if name == "FDIIsCabinet":
        pre.append("match pfdici { Some(p) => !p.is_null_logic() && p.addr_logic()@ % 4 == 0 "
                   "&& p.addr_logic()@ + 24 <= usize::MAX@ + 1, None => true }")
    return pre, []


def clauses(gate, signature, body):
    """Check symbol, ABI, parameter conversion and direct result forwarding."""
    m = re.fullmatch(r"unsafe fn (\w+)(?:<[^>]+>)?\(([^()]*)\) -> (.*?)(?: where .*)?", signature)
    if gate not in _DLL or not m:
        return [], []
    name, fields, result = m.groups()
    if gate == DFS:
        if not name.startswith("NetDfs") or name[6:] not in _RULES or result != "u32":
            return [], []
    elif name not in _CABINET or result != ("*mut core::ffi::c_void" if name.endswith("Create")
                                           else "windows_core::BOOL"):
        return [], []
    params, abi, args = [], [], []
    for field in fields.split(", "):
        arg, colon, ty = field.partition(": ")
        if not colon:
            return [], []
        params.append((arg, ty))
        if re.fullmatch(r"P\d+", ty):
            string = "windows_core::PCWSTR" if gate == DFS else "windows_core::PCSTR"
            if f"{ty}: windows_core::Param<{string}>" not in signature:
                return [], []
            ty, expr = string, arg + ".param().abi()"
        elif ty.startswith("Option<"):
            ty, expr = ty[7:-1], arg + ".unwrap_or(core::mem::zeroed()) as _"
        elif ty == "bool":
            ty, expr = "windows_core::BOOL", arg + ".into()"
        else:
            expr = arg + (" as _" if ty.startswith("*mut ") else "")
        abi.append(f"{arg} : {ty}")
        args.append(expr)
    expected = (f"windows_core::link!({_DLL[gate]} fn {name}({', '.join(abi)}) -> {result}); "
                f"unsafe {{ {name}({', '.join(args)}) }}")
    if expected != " ".join(body.split()):
        return [], []
    return _dfs(name[6:]) if gate == DFS else _cabinet(name, params)
