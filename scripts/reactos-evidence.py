"""Reproduce the advisory ReactOS case index offline. No C code is executed."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
from typing import NamedTuple

PIN = "2f40c31e5e7cbee91ebfa69e0c4394455198c664"
BASE = f"https://github.com/reactos/reactos/blob/{PIN}/modules/rostests"
REPORT = Path(__file__).resolve().parents[1] / "metadata" / "reactos.json"

CONVERSION = "apitests/kernel32/MultiByteToWideChar.c"
LOCALE = "winetests/kernel32/locale.c"
SCALING = "apitests/gdi32/LPtoDP.c"
PORT = "apitests/ws2_32/getservbyport.c"
BROADCAST = "apitests/ws2_32/broadcast.c"
ADDRESS = "apitests/ws2_32/getnameinfo.c"
HEAP = "winetests/kernel32/heap.c"
VOLUME = "winetests/kernel32/volume.c"
SYNC = "winetests/kernel32/sync.c"
PROCESS = "winetests/kernel32/process.c"
PATH = "winetests/kernel32/path.c"
PIPE = "winetests/kernel32/pipe.c"
FILE = "winetests/kernel32/file.c"
FINAL_PATH = "apitests/kernel32/GetFinalPathNameByHandle.c"
COM = "winetests/ole32/compobj.c"
SOCKET = "winetests/ws2_32/sock.c"

DIGESTS = {
    CONVERSION: "17c4069413a81c1922c525b1d22436c600c86496733dce108960bec7bcffa34a",
    LOCALE: "683924932341e9610a16528f8413ccb756d41a29d879d855133418cb85b6dc6b",
    SCALING: "00ddbc73d0d5976536dd9cc0bcab24acfbbabd9c0cacd7b7b31858d85d29c56b",
    PORT: "5be5c7e419567eee229a95c219110cc911cc50e292f45be4e96f11d8f41f5ae9",
    BROADCAST: "25265e1dfbef53c833081839c1b85c44041ccf63db3bfd5e2c06e7a9bbfe1e41",
    ADDRESS: "7bbcc49ec6993263725142d901041b73f40b64949fb6ed623ec82e2227c082e2",
    HEAP: "f24f845a0aad6b9a6521ab80212ce545b6ad8a0081f1a58a8eb383dac08c1068",
    VOLUME: "f4276fc7f2ef43dafc525b105a9d34cc6e88b9a1fbce0b54eb42ea5996c3e3b4",
    SYNC: "029534b2c056282cc6961cb0909cee2dbc2573cfb179e31ee2624eb431bd2ce9",
    PROCESS: "5096129aa53a6f9d76e177d2984d50826222997ac41be390e7d9b9464ef53971",
    PATH: "3018c90e9f6540198e586c61a745be0d1963383f3be72ce60fc254fd45b2a363",
    PIPE: "74641c39c10cf4abd2e4bed3b9c6e53d120759902ea09eb41647db40e5a4165f",
    FILE: "f3099eb6072d61482a7e634698c96d6fb12100282243786519a35345794c300c",
    FINAL_PATH: "948f7f7c550d3e4d9ca8deffe8c4b96d499e426e9b2c64b5683293c9d5f3b690",
    COM: "3de8edbd6dc6a150b98278eaa0d63e9072e2b315335ea44018132a8d4b333d5b",
    SOCKET: "3a9e74436febc35c610179f89d4b63b03e950d043276982afee37bc9e78cd48a",
}

# Reviewed table facts. Capacity zero denotes a null-destination query.
# Each value tuple holds input bytes, capacity, return and last-error field.
STRICT_ROWS = {
    47: ("6100", 0, 2, "0xBEAF"),
    56: ("6100", 4, 2, "0xBEAF"),
    60: ("6100", 1, 0, "ERROR_INSUFFICIENT_BUFFER"),
    77: ("c000", 0, 0, "ERROR_NO_UNICODE_TRANSLATION"),
}

# A call used by another test is not a test of the callee's postcondition.
SITES = [
    ("LCIDToLocaleName", LOCALE, 2994, 3009, "related-case",
     "A locale ID obtained from the default locale name is expected to yield a positive count. "
     "This differs from passing 1024 directly. ReactOS x64 has a skip guard."),
    ("MulDiv", SCALING, 373, 380, "reference-calculation",
     "The mapping test uses scaled coordinates as a reference with a tolerance of one. "
     "It does not establish a rounding law."),
    ("htons", PORT, 58, 58, "setup",
     "Port conversion prepares an argument for service lookup."),
    ("ntohs", PORT, 123, 125, "composed-check",
     "The converted service port is compared with the low 16 bits of the lookup input. "
     "This includes the service lookup and its input conversion."),
    ("htonl", BROADCAST, 90, 94, "setup",
     "The loopback conversion is used to exclude addresses from a broadcast test."),
    ("ntohl", ADDRESS, 33, 37, "setup",
     "The loopback conversion sets up a name lookup before Winsock initialization."),
]


class Case(NamedTuple):
    api: str
    path: str
    first: int
    last: int
    role: str
    anchors: tuple[str, ...]
    note: str


# An anchor is a C identifier in the cited range. It helps catch misplaced
# ranges even when a test file contains many calls to the same API.
RESOURCE_CASES = [
    Case("HeapAlloc", HEAP, 382, 387, "state-observation",
         ("HEAP_ZERO_MEMORY", "HeapSize"),
         "This allocation is checked for zeroes through the reported size."),
    Case("HeapReAlloc", HEAP, 389, 400, "state-observation",
         ("HEAP_ZERO_MEMORY", "HEAP_REALLOC_IN_PLACE_ONLY"),
         "The test checks zeroed growth of an already zeroed block and address stability "
         "on successful in-place changes. Other growth requests may fail."),
    Case("HeapAlloc", HEAP, 3478, 3498, "boundary-case",
         ("HEAP_PAGE_ALLOCS", "HEAP_TAIL_CHECKING_ENABLED", "HeapSize"),
         "With tail checking, bytes beyond the 17 requested bytes contain a diagnostic "
         "pattern. The fixture skips page heaps. Padding conveys no read permission."),
    Case("GlobalLock", HEAP, 1610, 1632, "boundary-case",
         ("GlobalUnlock", "entry", "flags"),
         "A movable block remains at the maximum byte count after an additional "
         "successful lock. The test releases the address after 255 unlocks."),
    Case("GlobalAlloc", HEAP, 2305, 2313, "state-observation",
         ("GMEM_MOVEABLE", "GlobalLock", "ERROR_DISCARDED", "GlobalFree"),
         "A zero-size movable allocation yields a handle. Locking fails as discarded. "
         "The native free then returns null."),
    Case("GlobalAlloc", HEAP, 2322, 2329, "state-observation",
         ("GMEM_ZEROINIT", "GlobalSize", "GlobalLock", "memcmp"),
         "The fixed block locks to the handle address and the requested prefix is zero. "
         "Its reported capacity may be larger."),
    Case("GlobalReAlloc", HEAP, 2345, 2358, "boundary-case",
         ("GMEM_MOVEABLE", "GMEM_ZEROINIT", "broken", "GlobalLock"),
         "The growth test tolerates a changed handle and checks both halves after locking. "
         "Its original contents were already zero."),
    Case("GlobalUnlock", HEAP, 2360, 2373, "state-observation",
         ("GlobalDiscard", "NO_ERROR", "GlobalFree"),
         "A locked block resists discard. The last unlock returns zero with NO_ERROR, "
         "then discard succeeds."),
    Case("LocalReAlloc", HEAP, 2471, 2486, "state-observation",
         ("LMEM_MOVEABLE", "LocalSize", "pLocalFree"),
         "Grow, discard and regrow a movable block. Reported capacity can exceed the "
         "requested size. The observed rounding is specific to this fixture."),
    Case("LocalUnlock", HEAP, 2490, 2519, "state-observation",
         ("LocalLock", "LocalHandle", "LocalFlags", "ERROR_SUCCESS", "ERROR_NOT_LOCKED"),
         "Two movable locks return the same address. The final and excess unlocks both "
         "return zero but expose different last-error values."),
    Case("CreateFileA", FILE, 2557, 2658, "state-observation",
         ("is_sharing_compatible", "FILE_SHARE_DELETE", "FILE_APPEND_DATA", "ERROR_SHARING_VIOLATION"),
         "The two-open matrix checks sharing in both directions. The helper treats opens "
         "without data, execute or delete access separately. Section objects need a different check."),
    Case("MapViewOfFile", FILE, 6390, 6411, "state-observation",
         ("CloseHandle", "SetEndOfFile", "ERROR_USER_MAPPED_FILE", "UnmapViewOfFile"),
         "The test closes the mapping handle before unmapping its view. A later attempted "
         "shrink fails with the view still present."),
    Case("GetFinalPathNameByHandleW", FINAL_PATH, 79, 116, "boundary-case",
         ("ExpectedStringLength", "VOLUME_NAME_DOS", "ok_eq_wstr", "ERROR_INVALID_PARAMETER"),
         "For this DOS path, short buffers and count queries include the terminator in "
         "the size. A successful write excludes it. The projected contract requires nonempty storage."),
    Case("GetTempPathA", PATH, 930, 947, "boundary-case",
         ("strlen", "lstrcmpiA"),
         "A successful count equals the string length. The test notes inconsistent "
         "legacy behavior for short buffers."),
    Case("GetTempPathW", PATH, 982, 1021, "boundary-case",
         ("lstrlenW", "len_with_null", "lstrcmpiW"),
         "Successful counts exclude the terminator. The query and one-unit buffer tests "
         "only require a lower bound on the needed size."),
    Case("GetVolumeNameForVolumeMountPointA", VOLUME, 281, 291, "boundary-case",
         ("strncmp", "ERROR_FILENAME_EXCED_RANGE"),
         "The test checks a volume GUID prefix on success and a ten-byte buffer failure. "
         "The prefix check alone leaves the rest of the name unconstrained."),
    Case("DuplicateHandle", PROCESS, 2487, 2548, "boundary-case",
         ("DUPLICATE_CLOSE_SOURCE", "DUPLICATE_SAME_ACCESS", "HANDLE_FLAG_PROTECT_FROM_CLOSE", "is_reactos"),
         "The same-process file test expects numeric reuse after close-and-duplicate. "
         "With close protection it expects a distinct value and keeps using the source. "
         "The harness skips this function on ReactOS x64."),
    Case("DuplicateHandle", FILE, 5229, 5249, "related-case",
         ("is_access_compatible", "todo_wine_if", "ERROR_ACCESS_DENIED"),
         "The access matrix varies requested rights for file handles. Several comparisons "
         "are marked todo_wine_if. The test does not imply a general rights-subset rule."),
    Case("CancelIoEx", PIPE, 3077, 3122, "state-observation",
         ("ERROR_NOT_FOUND", "ERROR_OPERATION_ABORTED", "cancel_overlapped", "overlapped_read_sync"),
         "A second cancellation finds no matching read. Aborted completion is checked "
         "separately. A later write has already been partially read when cancelled. "
         "The harness skips this portion if CancelIoEx is unavailable."),
    Case("ReleaseSemaphore", SYNC, 157, 172, "state-observation",
         ("CreateSemaphoreW", "SignalObjectAndWait", "WAIT_FAILED", "WAIT_OBJECT_0"),
         "After a successful signal and wait on two distinct semaphores, the full one "
         "rejects a release and the consumed one accepts it. Both omit the optional count."),
    Case("WaitForSingleObject", SYNC, 257, 304, "state-observation",
         ("INFINITE", "ReleaseMutex", "WAIT_FAILED", "ERROR_NOT_OWNER", "todo_wine"),
         "A mutex owner acquires recursively through multiple handles. One wait fails "
         "for insufficient rights. The excess release fails after the depth is exhausted. "
         "Some access-mask expectations are marked todo_wine."),
    Case("WaitForMultipleObjects", SYNC, 1398, 1425, "state-observation",
         ("MAXIMUM_WAIT_OBJECTS", "ResetEvent", "WAIT_OBJECT_0"),
         "Repeated wait-any calls select the lowest ready index. The manual event stays "
         "ready until reset. Each auto-reset event is then consumed in order."),
    Case("IUnknown_AddRef", COM, 1083, 1106, "test-double",
         ("Test_IUnknown_QueryInterface", "E_NOINTERFACE", "S_OK", "IID_IUnknown"),
         "A test implementation acquires one credit on a successful query. Its non-heap "
         "AddRef stub returns a constant, so the value cannot establish a global count."),
    Case("CoInitializeEx", COM, 3614, 3640, "state-observation",
         ("COINIT_MULTITHREADED", "COINIT_APARTMENTTHREADED", "S_FALSE", "CoUninitialize"),
         "The initial observation depends on thread history. Repeating the same mode "
         "returns S_FALSE in this fixture and is followed by uninitialization."),
    Case("setsockopt", SOCKET, 343, 354, "boundary-case",
         ("INVALID_SOCKET", "SOL_SOCKET", "SO_OPENTYPE", "getsockopt"),
         "The SO_OPENTYPE setup expects both calls to succeed and round-trip the value "
         "with INVALID_SOCKET. Avoid blanket sentinel-failure rules for socket options."),
    Case("getsockopt", SOCKET, 1612, 1617, "boundary-case",
         ("INVALID_SOCKET", "SOL_SOCKET", "SO_PROTOCOL_INFOA", "WSAENOTSOCK"),
         "Requesting protocol information with INVALID_SOCKET fails even with supplied "
         "storage. The option differs from SO_OPENTYPE."),
    Case("select", SOCKET, 3868, 3889, "boundary-case",
         ("FD_SET", "INVALID_SOCKET", "SOCKET_ERROR", "WSAENOTSOCK"),
         "The read, write and exception sets are each tested with INVALID_SOCKET. "
         "The Rust signature alone cannot establish the pointed-to sets' contents."),
]


def check_site(lines, name, path, first, last, anchors=()):
    if not 1 <= first <= last <= len(lines):
        raise ValueError(f"invalid source range at {path}:{first}-{last}")
    site = "\n".join(lines[first - 1:last])
    # Ignore comments and diagnostic string literals. These ranges begin
    # outside block comments. This is a lexical check, not a C evaluator.
    code = re.sub(r'//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)*\'', " ", site, flags=re.S)
    if not re.search(rf"\bp?{re.escape(name)}\s*\(", code):
        raise ValueError(f"review {name} at {path}:{first}")
    tokens = set(re.findall(r"\b[A-Za-z_]\w*\b", code))
    for anchor in anchors:
        if anchor not in tokens:
            raise ValueError(f"missing {anchor} at {path}:{first}")


def read_pinned(root, path, digest):
    data = (root / "modules/rostests" / path).read_bytes().replace(b"\r\n", b"\n")
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"{path}: digest mismatch for {PIN}")
    return data.decode("utf-8").splitlines()


def strict_row(line):
    """Recognize only this table's explicit-length, strict UTF-8 sample shape."""
    row = re.fullmatch(
        r'\s*\{\s*__LINE__,\s*\{0x000,0xA00\},\s*(\d+),\s*(\w+),\s*'
        r'CP_UTF8,\s*MB_ERR_INVALID_CHARS,\s*"(\\x[0-9a-fA-F]{2}|[a-zA-Z])",'
        r'\s*2(?:,\s*(\d+),\s*\{[^{}]*\},\s*\d+)?\s*\},\s*',
        line,
    )
    if not row:
        raise ValueError("unrecognized strict conversion row")
    result, error, char, capacity = row.groups()
    first = ord(char) if len(char) == 1 else int(char[2:], 16)
    return (f"{first:02x}00", int(capacity or 0), int(result), error)


def location(path, start, end):
    return {"file": path, "lines": [start, end], "url": f"{BASE}/{path}#L{start}-L{end}"}


def snapshot(root=None):
    files = {} if root is None else {
        path: read_pinned(root, path, sha) for path, sha in DIGESTS.items()
    }
    records = []
    for line, facts in STRICT_ROWS.items():
        if files and strict_row(files[CONVERSION][line - 1]) != facts:
            raise ValueError(f"review conversion row {line}")
        data, capacity, result, error = facts
        records.append({
            "api": "MultiByteToWideChar", "role": "direct-case",
            "source": location(CONVERSION, line, line),
            "input_hex": data, "source_bytes": 2, "capacity_u16": capacity,
            "code_page": 65001, "flags": 8, "expected_return": result,
            "error_field": error, "version_range": ["0x000", "0xA00"],
        })
    for name, path, first, last, role, note in SITES:
        if files:
            check_site(files[path], name, path, first, last)
        records.append({"api": name, "role": role, "note": note,
                        "source": location(path, first, last)})
    for case in RESOURCE_CASES:
        if files:
            check_site(files[case.path], case.api, case.path, case.first, case.last, case.anchors)
        records.append({
            "api": case.api, "role": case.role, "note": case.note,
            "source": location(case.path, case.first, case.last),
            "anchors": list(case.anchors),
        })
    return {
        "revision": PIN, "repository": "reactos/reactos", "advisory_only": True,
        "sha256_lf": DIGESTS,
        "conversion_harness": [location(CONVERSION, a, b) for a, b in
                               [(246, 254), (257, 296), (321, 325)]],
        "records": records,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkout", type=Path, help="Local ReactOS root at the pinned revision")
    parser.add_argument("--check", action="store_true", help="Compare with the committed index")
    args = parser.parse_args()
    if not args.check and args.checkout is None:
        parser.error("regeneration requires --checkout")
    try:
        index = snapshot(args.checkout)
        content = json.dumps(index, indent=2, sort_keys=True) + "\n"
        if args.check:
            if REPORT.read_text(encoding="utf-8") != content:
                raise ValueError("stale ReactOS evidence index")
        else:
            REPORT.write_text(content, encoding="utf-8", newline="\n")
    except (OSError, ValueError, IndexError) as err:
        print(err, file=sys.stderr)
        return 1
    print(f"{len(index['records'])} advisory records. "
          + ("Pinned sources checked." if args.checkout else "Index only. Sources not checked."))
    return 0


if __name__ == "__main__":
    sys.exit(main())
