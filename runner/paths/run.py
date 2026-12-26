"""Test owned local file handles and path APIs in a fresh temporary directory."""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PACKAGE = Path(__file__).resolve().parent
METADATA = PACKAGE.parents[1] / "metadata"
PREFIX = "windows::Win32::Storage::FileSystem::"


def ids():
    catalog = json.loads((METADATA / "contracts.json").read_text(encoding="utf-8"))["apis"]
    planned = sorted(row["id"] for row in catalog
                     if row["id"].startswith(PREFIX)
                     and Path(row["contract"]).stem in {"files", "open", "metadata", "path_names", "paths"}
                     and not any(word in row["id"] for word in (
                         "Volume", "Drive", "Transacted", "OpenFileById", "GetTempPathW")))
    source = (PACKAGE / "src/native.rs").read_text(encoding="utf-8")
    calls = {PREFIX + name for name in re.findall(r"\bcall!\(\s*(\w+)\(", source)}
    if len(planned) != 29 or planned != sorted(calls):
        raise ValueError(f"PATH scenario drift {sorted(set(planned) ^ calls)}")
    return planned


def evidence(planned, stdout):
    observed = Counter()
    for line in stdout.splitlines():
        match = re.fullmatch(r"PATH\t(\w+)", line)
        if not match:
            raise ValueError(f"unrecognized PATH trace {line!r}")
        observed[PREFIX + match[1]] += 1
    if sorted(observed) != planned:
        raise ValueError(f"incomplete PATH trace {sorted(set(planned) ^ observed.keys())}")
    return {"schema": 1, "observations": [
        {"id": target, "calls": observed[target], "kind": "scenario"}
        for target in planned
    ]}


def check(planned):
    subprocess.run(["cargo", "test", "--locked"], cwd=PACKAGE, check=True)
    trace = "".join(f"PATH\t{item.removeprefix(PREFIX)}\n" for item in planned)
    for mutant in [trace.split("\n", 1)[1], trace + "PATH\tunknown", trace + "count=1"]:
        try:
            evidence(planned, mutant)
        except ValueError:
            continue
        raise AssertionError("PATH trace mutation escaped detection")
    rows = evidence(planned, trace * 2)["observations"]
    if any(row["calls"] != 2 for row in rows):
        raise AssertionError("PATH repeated call count mismatch")


def native(planned):
    if sys.platform != "win32":
        raise SystemExit("Native PATH conformance requires Windows")
    with tempfile.TemporaryDirectory(prefix="wincheck-") as root:
        # Restrict temporary path lookups to child-process variables. The
        # executable changes directory only after creating its own fixture.
        env = dict(os.environ, TEMP=root, TMP=root)
        proc = subprocess.run(["cargo", "run", "--release", "--locked", "--", root],
                              cwd=PACKAGE, env=env, text=True, stdout=subprocess.PIPE)
    if proc.returncode:
        print("Last PATH calls before failure", file=sys.stderr)
        print("\n".join(proc.stdout.splitlines()[-8:]), file=sys.stderr)
        proc.check_returncode()
    report = evidence(planned, proc.stdout)
    print(f"Passed {len(proc.stdout.splitlines())} PATH calls across {len(planned)} APIs")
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
