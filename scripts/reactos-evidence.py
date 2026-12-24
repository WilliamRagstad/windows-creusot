"""Reproduce the advisory ReactOS case index offline. No C code is executed."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

PIN = "2f40c31e5e7cbee91ebfa69e0c4394455198c664"
BASE = f"https://github.com/reactos/reactos/blob/{PIN}/modules/rostests"
REPORT = Path(__file__).resolve().parents[1] / "metadata" / "reactos.json"

CONVERSION = "apitests/kernel32/MultiByteToWideChar.c"
LOCALE = "winetests/kernel32/locale.c"
SCALING = "apitests/gdi32/LPtoDP.c"
PORT = "apitests/ws2_32/getservbyport.c"
BROADCAST = "apitests/ws2_32/broadcast.c"
ADDRESS = "apitests/ws2_32/getnameinfo.c"

DIGESTS = {
    CONVERSION: "17c4069413a81c1922c525b1d22436c600c86496733dce108960bec7bcffa34a",
    LOCALE: "683924932341e9610a16528f8413ccb756d41a29d879d855133418cb85b6dc6b",
    SCALING: "00ddbc73d0d5976536dd9cc0bcab24acfbbabd9c0cacd7b7b31858d85d29c56b",
    PORT: "5be5c7e419567eee229a95c219110cc911cc50e292f45be4e96f11d8f41f5ae9",
    BROADCAST: "25265e1dfbef53c833081839c1b85c44041ccf63db3bfd5e2c06e7a9bbfe1e41",
    ADDRESS: "7bbcc49ec6993263725142d901041b73f40b64949fb6ed623ec82e2227c082e2",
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
            site = "\n".join(files[path][first - 1:last])
            if last > len(files[path]) or not re.search(rf"\bp?{name}\s*\(", site):
                raise ValueError(f"review {name} at {path}:{first}")
        records.append({"api": name, "role": role, "note": note,
                        "source": location(path, first, last)})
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
