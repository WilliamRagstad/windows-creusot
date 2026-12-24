"""Produce review-only SAL records from a pinned, local Win32 SDK snapshot."""
import argparse
import hashlib
import json
from pathlib import Path
import re

REVISION = "d6d7983138d82991cdaf76f855dc0ab3b70bb8a5"
UM = "generation/WinSDK/RecompiledIdlHeaders/um"
SNAPSHOT = {
    "stringapiset.h": (
        "8f65823f09bb429d1d38a8111e47ee27a9564a2f8601509682a63ac35218084f",
        [
            "CompareStringEx", "CompareStringOrdinal", "CompareStringW", "FoldStringW",
            "MultiByteToWideChar", "WideCharToMultiByte",
        ],
    ),
    "WinNls.h": (
        "49155d6b07837061155d477e78e44be1dae5456eb94eb5c9ac21e46bd1bf0c05",
        [
            "CompareStringA", "FindNLSString", "FindNLSStringEx", "FoldStringA", "GetCalendarInfoA",
            "GetCalendarInfoEx", "GetCalendarInfoW", "GetCurrencyFormatA", "GetCurrencyFormatEx",
            "GetCurrencyFormatW", "GetDurationFormat", "GetDurationFormatEx", "GetGeoInfoA",
            "GetGeoInfoEx", "GetGeoInfoW", "GetLocaleInfoA", "GetLocaleInfoEx", "GetLocaleInfoW",
            "GetNumberFormatA", "GetNumberFormatEx", "GetNumberFormatW",
            "GetSystemDefaultLocaleName", "GetUserDefaultGeoName", "GetUserDefaultLocaleName",
            "LCIDToLocaleName", "LCMapStringA", "LCMapStringEx", "LCMapStringW",
            "ResolveLocaleName",
        ],
    ),
    "WinBase.h": (
        "c0ac06ea6b2335bd085af0e3071f9dd099bf9bd4c2f79ba2034b4813636cd7c1",
        [
            "BeginUpdateResourceA", "BeginUpdateResourceW", "CreateFileMappingA",
            "CreateFileMappingNumaA", "CreateFileTransactedA", "CreateFileTransactedW",
            "CreateMailslotA", "CreateMailslotW", "CreateNamedPipeA", "CreateSemaphoreA",
            "CreateSemaphoreExA", "DeleteAtom", "FindFirstFileNameTransactedW",
            "FindFirstFileTransactedA", "FindFirstFileTransactedW", "FindFirstStreamTransactedW",
            "FindFirstVolumeA", "FindFirstVolumeMountPointA", "FindFirstVolumeMountPointW",
            "FindResourceA", "FindResourceExA", "GetActiveProcessorCount", "GetAtomNameA",
            "GetAtomNameW", "GetDllDirectoryA", "GetDllDirectoryW", "GetFullPathNameTransactedA",
            "GetFullPathNameTransactedW", "GetLogicalDriveStringsA", "GetLongPathNameTransactedA",
            "GetLongPathNameTransactedW", "GetMaximumProcessorCount", "GetPrivateProfileSectionA",
            "GetPrivateProfileSectionNamesA", "GetPrivateProfileSectionNamesW",
            "GetPrivateProfileSectionW", "GetPrivateProfileStringA", "GetPrivateProfileStringW",
            "GetProfileSectionA", "GetProfileSectionW", "GetProfileStringA", "GetProfileStringW",
            "GetShortPathNameA", "GetVolumeNameForVolumeMountPointA", "GetVolumePathNameA",
            "GlobalAlloc", "GlobalDeleteAtom", "GlobalFree", "GlobalGetAtomNameA",
            "GlobalGetAtomNameW", "GlobalHandle", "GlobalReAlloc", "LoadPackagedLibrary",
            "LocalAlloc", "LocalFree", "LocalHandle", "LocalReAlloc", "MulDiv", "OpenFileById",
            "OpenFileMappingA", "QueryDosDeviceA", "ReOpenFile", "SignalObjectAndWait", "lstrcpynA",
            "lstrcpynW",
        ],
    ),
    "WinSock2.h": (
        "26b18250c1328cf2592fff012c34e3d16c8197c7131cddc6f69bcd3bf88b7d58",
        [
            "GetHostNameW", "WSAAsyncSelect", "WSACancelAsyncRequest", "WSAConnect",
            "WSADuplicateSocketA", "WSADuplicateSocketW", "WSAEnumNetworkEvents",
            "WSAEnumProtocolsA", "WSAEnumProtocolsW", "WSAEventSelect", "WSAHtonl", "WSAHtons",
            "WSAJoinLeaf", "WSANtohl", "WSANtohs", "WSAPoll", "WSARecvDisconnect",
            "WSASendDisconnect", "WSASocketA", "WSASocketW", "WSAStartup",
            "WSAWaitForMultipleEvents", "accept", "bind", "closesocket", "connect", "gethostname",
            "getpeername", "getsockname", "getsockopt", "htonl", "htons", "listen", "ntohl",
            "ntohs", "recv", "recvfrom", "select", "send", "sendto", "setsockopt", "shutdown",
            "socket",
        ],
    ),
}
OUTPUT = Path(__file__).resolve().parents[1] / "metadata/sal.json"
IDENT = r"[A-Za-z_]\w*"
REACTOS = (
    "https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/"
    "modules/rostests/apitests/kernel32/MultiByteToWideChar.c#L41-L52"
)


# Only these individual declarations and SAL forms are reviewed. Keep raw
# qualifiers separate from units. A pointer-to-pointer is not a buffer.
PARAMETER = re.compile(
    rf"(_\w+_)(?:\(([^()]*(?:\([^()]*\)[^()]*)?)\))?\s+"
    rf"(?:(__out_data_source\(NETWORK\))\s+)?"
    rf"(?:(?:IN|OUT)\s+)?((?:CONST |const )?(?:struct )?{IDENT}(?: FAR)?(?:\s*\*)?)"
    rf"(?:\s+|(?<=\*))({IDENT})"
)
RETURN_TYPES = {
    "int", "u_short", "u_long", "SOCKET", "HGLOBAL", "HLOCAL", "DWORD", "ATOM",
    "HANDLE", "LPSTR", "LPWSTR", "HMODULE", "HRSRC", "UINT", "BOOL",
}
COUNT_TYPES = {"int", "DWORD", "UINT", "SIZE_T"}
READ_TYPES = {
    "PCNZCH": "bytes", "LPCSTR": "bytes", "LPCWSTR": "u16",
    "const char FAR *": "bytes", "const struct sockaddr FAR *": "bytes",
}
WRITE_TYPES = {"LPSTR": "bytes", "char FAR *": "bytes", "LPWSTR": "u16", "PWSTR": "u16"}


def declaration(lines, name):
    """Recognize only the one-parameter-per-line SDK prototype layout."""
    matches = [
        i for i, line in enumerate(lines)
        if re.fullmatch(re.escape(name) + r"\s*\(", line.strip())
    ]
    if len(matches) != 1:
        raise ValueError(f"{name}: expected one prototype, found {len(matches)}")
    head = matches[0]
    start = head
    while start > 0 and lines[start].strip() not in ("WINBASEAPI", "WINSOCK_API_LINKAGE"):
        start -= 1
    if (head < start + 3 or lines[start].strip() not in ("WINBASEAPI", "WINSOCK_API_LINKAGE")
            or lines[head - 1].strip() not in ("WINAPI", "WSAAPI")
            or lines[head - 2].strip() not in RETURN_TYPES):
        raise ValueError(f"{name}: unrecognized function header")

    params = []
    skipped = []
    # Stop on any unfamiliar parameter layout. Never guess which count
    # belongs to which pointer after a parse error.
    for i in range(head + 1, len(lines)):
        text = lines[i].strip()
        end = text.endswith(");")
        if end:
            text = text[:-2].strip()
        if text:
            param = PARAMETER.fullmatch(text.removesuffix(","))
            if not param:
                raise ValueError(f"{name}:{i + 1}: unrecognized parameter")
            annotation, args, extra, c_type, field = param.groups()
            if extra:
                skipped.append({"line": i + 1, "kind": extra.partition("(")[0]})
            params.append((i + 1, annotation, args, c_type, field))
        if end:
            break
    else:
        raise ValueError(f"{name}: unterminated prototype")
    if not params or len({p[-1] for p in params}) != len(params):
        raise ValueError(f"{name}: missing or duplicate parameter")

    counts = {field for _, ann, args, ty, field in params
              if ann == "_In_" and args is None and ty in COUNT_TYPES}
    success = None
    allocation = None
    for pos in range(start + 1, head - 2):
        text = lines[pos].strip()
        guard = re.fullmatch(
            rf"_Success_\((return != (?:0|NULL)|return==0|return != 0 && return <=? ({IDENT}))\)",
            text,
        )
        size = re.fullmatch(rf"_Post_writable_byte_size_\(({IDENT})\)", text)
        if guard and (guard[2] is None or guard[2] in counts):
            if success:
                raise ValueError(f"{name}: duplicate success guard")
            success = {"line": pos + 1, "predicate": guard[1]}
        elif size and size[1] in counts and success and success["predicate"] == "return != NULL":
            allocation = {"line": pos + 1, "when": "success", "count": size[1]}
        else:
            skipped.append({"line": pos + 1, "kind": text.partition("(")[0]})

    inputs = []
    outputs = []
    releases = []
    for line, ann, args, ty, field in params:
        entry = {"line": line, "name": field, "type": ty}
        if ann in ("_In_", "_In_opt_") and args is None:
            if ann == "_In_opt_":
                entry["optional"] = True
            inputs.append(entry)
            continue
        if ann in ("_Frees_ptr_", "_Frees_ptr_opt_") and args is None:
            entry["optional"] = ann == "_Frees_ptr_opt_"
            releases.append(entry)
            continue
        terms = [term.strip() for term in args.split(",")] if args else []
        if terms and terms[0] in counts:
            if (ty in READ_TYPES and len(terms) == 1
                    and ann in ("_In_reads_", "_In_reads_bytes_", "_In_reads_bytes_opt_")
                    and ("bytes" not in ann or READ_TYPES[ty] == "bytes")):
                entry["optional"] = ann.endswith("_opt_")
                entry["reads_" + READ_TYPES[ty]] = terms[0]
                inputs.append(entry)
                continue
            count = ann in ("_Out_writes_to_", "_Out_writes_to_opt_",
                            "_Out_writes_bytes_to_", "_Out_writes_bytes_to_opt_")
            plain = ann in ("_Out_writes_", "_Out_writes_z_", "_Out_writes_opt_",
                            "_Out_writes_bytes_")
            if (ty in WRITE_TYPES and ("bytes" not in ann or WRITE_TYPES[ty] == "bytes")
                    and ((plain and len(terms) == 1)
                         or (count and terms[1:] in (["return"], ["return + 1"])))):
                unit = WRITE_TYPES[ty]
                entry["optional"] = ann.endswith("_opt_")
                entry["capacity_" + unit] = terms[0]
                if count:
                    # An unguarded return can represent failure or a larger
                    # required size. Never report such a count as initialized.
                    exact = f"return != 0 && return < {terms[0]}"
                    if success and ((success["predicate"] == "return != 0" and terms[1] == "return")
                                    or success["predicate"] == exact):
                        entry["initialized_" + unit] = {
                            "when": f"success && {field} != NULL && {terms[0]} > 0",
                            "count": terms[1],
                        }
                    else:
                        entry["declared_count_" + unit] = terms[1]
                outputs.append(entry)
                continue
        skipped.append({"line": line, "kind": ann})
    return {
        "api": name,
        "lines": [start + 1, i + 1],
        "inputs": inputs,
        "outputs": outputs,
        "success_guard": success,
        "skipped": sorted(skipped, key=lambda e: e["line"]),
        **({"release_parameters": releases} if releases else {}),
        **({"post_writable_bytes": allocation} if allocation else {}),
    }


def extract(headers):
    records = []
    for header, (expected, names) in SNAPSHOT.items():
        data = (headers / header).read_bytes().replace(b"\r\n", b"\n")
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"{header}: content differs from pinned SDK")
        lines = data.decode("utf-8").split("\n")
        for name in names:
            record = declaration(lines, name)
            start, end = record["lines"]
            record["source"] = (
                f"https://github.com/microsoft/win32metadata/blob/{REVISION}/"
                f"{UM}/{header}#L{start}-L{end}"
            )
            if name == "MultiByteToWideChar":
                record["related_test"] = REACTOS
            records.append(record)
    return {
        "schema": "windows-creusot/sal/2",
        "status": "candidate-only",
        "revision": REVISION,
        "records": sorted(records, key=lambda x: x["api"]),
    }


def render(data):
    return (json.dumps(data, indent=2, sort_keys=True) + "\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--headers", type=Path, required=True, help=f"Local {UM} directory")
    parser.add_argument("--check", action="store_true", help="Fail on stale metadata")
    args = parser.parse_args()
    try:
        output = render(extract(args.headers))
        if args.check:
            if output != OUTPUT.read_bytes():
                parser.error("metadata/sal.json differs from extracted candidates")
        else:
            OUTPUT.parent.mkdir(parents=True, exist_ok=True)
            OUTPUT.write_bytes(output)
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
