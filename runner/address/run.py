"""Plan or exercise the local WinSock scenarios on Windows."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile


PACKAGE = Path(__file__).resolve().parent
METADATA = PACKAGE.parents[1] / "metadata" / "contracts.json"


PREFIX = "windows::Win32::Networking::WinSock::"
LOCAL = {
    "WSAStartup", "WSACleanup", "WSACreateEvent", "WSAWaitForMultipleEvents",
    "inet_pton", "inet_ntop", "InetPtonW", "InetNtopW", "htonl", "htons", "ntohl", "ntohs",
    "WSAAddressToStringA", "WSAAddressToStringW", "WSAStringToAddressA", "WSAStringToAddressW",
}


def ids():
    metadata = json.loads(METADATA.read_text(encoding="utf-8"))
    prefix = ("RtlIpv4", "RtlIpv6", "RtlEthernet")
    names = [a["id"][len(PREFIX):] for a in metadata["apis"] if a["id"].startswith(PREFIX)]
    planned = sorted(PREFIX + name for name in names if name in LOCAL or name.startswith(prefix))
    if len(planned) != 36 or len(set(planned)) != 36:
        raise ValueError("review the local WinSock inventory and update fixtures")
    return planned


def check(planned):
    source = (PACKAGE / "src" / "native.rs").read_text(encoding="utf-8")
    calls = re.findall(r"call!\(\s*\w+\s*,\s*(\w+)\(", source)
    declared = {PREFIX + name for name in calls}
    if set(planned) != declared:
        raise ValueError(f"WinSock scenario mismatch {set(planned) ^ declared}")
    subprocess.run(["cargo", "test", "--locked"], cwd=PACKAGE, check=True)


def native(output, planned):
    output = output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.unlink(missing_ok=True)
    if sys.platform != "win32":
        raise SystemExit("Native WinSock conformance requires Windows")
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        report = Path(tmp) / "address.json"
        subprocess.run(
            ["cargo", "run", "--release", "--locked", "--", str(report)],
            cwd=PACKAGE, check=True,
        )
        obj = json.loads(report.read_text(encoding="utf-8"))
        rows = obj["observations"]
        if obj["schema"] != 1 or sorted(row["id"] for row in rows) != planned:
            raise ValueError("incomplete or unexpected WinSock observations")
        for row in rows:
            if row["kind"] != "scenario" or type(row["calls"]) is not int or row["calls"] < 1:
                raise ValueError(f"invalid WinSock observation {row}")
        report.replace(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true", help="check scenarios and portable models")
    action.add_argument("--plan", type=Path, help="write the intended API ids")
    action.add_argument("--native", action="store_true", help="execute on Windows")
    parser.add_argument("--output", type=Path, help="native observations JSON")
    args = parser.parse_args()
    if args.native != (args.output is not None):
        parser.error("--native and --output must be supplied together")
    planned = ids()
    if args.plan:
        args.plan.parent.mkdir(parents=True, exist_ok=True)
        args.plan.write_text(
            json.dumps({"schema": 1, "ids": planned}, indent=2) + "\n", encoding="utf-8"
        )
    elif args.check:
        check(planned)
    else:
        native(args.output, planned)


if __name__ == "__main__":
    main()
