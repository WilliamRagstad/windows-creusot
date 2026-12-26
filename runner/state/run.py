"""Plan or run private, owned-resource state transitions."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def budget(key):
    owner, method = key.rsplit("::", 1)
    if owner.startswith("core::"):
        return 3 * 65536
    if owner.endswith("::Ole"):
        return 2 if method.endswith("FromBool") else 65536 + 6
    if "::Graphics::Gdi" in owner:
        return 32
    if owner.endswith("::Memory"):
        if method.startswith(("Global", "Local")):
            return 12 * 2
        if method in {"GetProcessHeap", "HeapCreate"}:
            return 1
        return 2 * 9 * (2 if method == "RtlCompareMemory" else 1)
    if method == "free":
        return 4 if owner.endswith("::HANDLE") else 12
    return {
        "NtQueryObject": 12, "NtClose": 4, "DuplicateHandle": 4, "GetHandleInformation": 4,
        "GlobalFree": 12, "LocalFree": 13, "GetCurrentProcess": 1, "CreateEventW": 4,
        "SetEvent": 16, "ResetEvent": 4, "WaitForSingleObject": 24,
    }[method]


def plan():
    src = (HERE / "src/main.rs").read_text()
    keys = re.findall(r'(?:observe|release)!\(\s*c,\s*"([^"]+)"', src)
    if not keys or len(keys) != len(re.findall(r'(?:observe|release)!\(\s*c,(?!\s*\$id,)', src)):
        raise ValueError("unaccounted state transition")
    keys.extend(re.findall(r'narrow!\(\s*"([^"]+)"', src))
    exact = {"windows::" + key: budget(key) for key in keys}
    return {"schema": 1, "ids": sorted(exact), "exact": exact}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    expected = plan()
    if args.plan:
        args.plan.write_text(json.dumps(expected))
    if args.native:
        if sys.platform != "win32" or not args.output:
            parser.error("--native needs Windows and --output")
        args.output.unlink(missing_ok=True)
        raw = subprocess.check_output(["cargo", "run", "--locked", "--quiet"], cwd=HERE)
        report = json.loads(raw)
        rows = report["observations"]
        if (sorted(row["id"] for row in rows) != expected["ids"]
                or any(row["calls"] != expected["exact"][row["id"]] for row in rows)):
            raise ValueError("unexpected state coverage")
        args.output.write_bytes(raw)


if __name__ == "__main__":
    main()
