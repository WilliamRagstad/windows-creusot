"""Plan or exercise the dedicated NLS string, number, date and calendar contracts."""

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys

PACKAGE = Path(__file__).resolve().parent
METADATA = PACKAGE.parents[1] / "metadata"
PREFIX = "windows::Win32::Globalization::"


def ids():
    catalog = json.loads((METADATA / "contracts.json").read_text(encoding="utf-8"))["apis"]
    planned = sorted(row["id"] for row in catalog
                     if row["id"].startswith(PREFIX)
                     and row["feature"] in {"proof-text", "proof-time"}
                     and not Path(row["contract"]).stem.startswith("icu"))
    source = (PACKAGE / "src/native.rs").read_text(encoding="utf-8")
    calls = {PREFIX + name for name in re.findall(r"\bcall!\(\s*(\w+)\(", source)}
    if len(planned) != 44 or planned != sorted(calls):
        raise ValueError(f"NLS scenario drift {sorted(set(planned) ^ calls)}")
    return planned


def evidence(planned, stdout):
    observed = Counter()
    for line in stdout.splitlines():
        match = re.fullmatch(r"NLS\t(\w+)", line)
        if not match:
            raise ValueError(f"unrecognized NLS trace {line!r}")
        observed[PREFIX + match[1]] += 1
    if sorted(observed) != planned:
        raise ValueError(f"incomplete NLS trace {sorted(set(planned) ^ observed.keys())}")
    return {"schema": 1, "observations": [
        {"id": target, "calls": observed[target], "kind": "scenario"}
        for target in planned
    ]}


def check(planned):
    subprocess.run(["cargo", "test", "--locked"], cwd=PACKAGE, check=True)
    trace = "".join(f"NLS\t{item.removeprefix(PREFIX)}\n" for item in planned)
    for mutant in [trace.split("\n", 1)[1], trace + "NLS\tunknown", trace + "count=1"]:
        try:
            evidence(planned, mutant)
        except ValueError:
            continue
        raise AssertionError("NLS trace mutation escaped detection")
    rows = evidence(planned, trace * 2)["observations"]
    if any(row["calls"] != 2 for row in rows):
        raise AssertionError("NLS repeated call count mismatch")


def native(planned):
    if sys.platform != "win32":
        raise SystemExit("Native NLS conformance requires Windows")
    proc = subprocess.run(["cargo", "run", "--release", "--locked"], cwd=PACKAGE,
                          text=True, stdout=subprocess.PIPE)
    if proc.returncode:
        print("Last NLS calls before failure", file=sys.stderr)
        print("\n".join(proc.stdout.splitlines()[-8:]), file=sys.stderr)
        proc.check_returncode()
    report = evidence(planned, proc.stdout)
    print(f"Passed {len(proc.stdout.splitlines())} NLS calls across {len(planned)} APIs")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="run portable mutation tests")
    mode.add_argument("--native", action="store_true", help="exercise real Windows APIs")
    mode.add_argument("--plan", type=Path, help="write the IDs without executing Windows")
    parser.add_argument("--output", type=Path, help="path for native observations")
    args = parser.parse_args()
    if args.native != (args.output is not None):
        parser.error("--native and --output must be supplied together")
    planned = ids()
    if args.check:
        check(planned)
        return
    path = args.plan or args.output
    path.parent.mkdir(parents=True, exist_ok=True)
    if args.native:
        path.unlink(missing_ok=True)
        data = native(planned)
    else:
        data = {"schema": 1, "ids": planned}
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
