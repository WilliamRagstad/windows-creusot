#!/usr/bin/env python3
"""Exercise the dedicated GDI functions outside the separate state campaign."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
PREFIX = "windows::Win32::Graphics::Gdi::"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def plan():
    # The worker creates both a bottom-up and a top-down DIB, on two fresh
    # memory DCs. One private, never-shown window supplies the last four APIs.
    per_dc = {
        "CreateDIBSection": 1, "GetDIBColorTable": 3, "SetDIBColorTable": 3,
        "GetPaletteEntries": 4, "SetPaletteEntries": 3,
        "CombineRgn": 6, "ExcludeClipRect": 1, "ExtSelectClipRgn": 6,
        "GetClipBox": 1, "GetClipRgn": 9, "GetRandomRgn": 1,
        "IntersectClipRect": 2, "OffsetClipRgn": 1, "OffsetRgn": 1,
        "SelectClipRgn": 6, "SetMetaRgn": 1,
    }
    # Read the initial state, visit every defined mode, then restore it.
    for family, choices in {
        "ArcDirection": 2, "BkMode": 2, "GraphicsMode": 2, "PolyFillMode": 2,
        "MapMode": 8, "ROP2": 16, "StretchBltMode": 4,
    }.items():
        per_dc["Get" + family] = choices + 2
        per_dc["Set" + family] = choices + 1
    counts = {name: 2 * n for name, n in per_dc.items()}
    counts.update(GetWindowRgn=2, GetWindowRgnBox=2, GetUpdateRgn=3, ExcludeUpdateRgn=1)
    source = (HERE / "src/main.rs").read_text(encoding="utf-8")
    calls = set(re.findall(r"event!\((\w+)\(", source))
    ledger = HERE.parents[1] / "metadata/contracts.json"
    contract_ids = {row["id"] for row in json.loads(ledger.read_text(encoding="utf-8"))["apis"]
                    if row["id"].startswith(PREFIX)}
    require(calls == set(counts), "event plan drift " + str(calls ^ set(counts)))
    exact = {PREFIX + k: v for k, v in counts.items()}
    require(set(exact) | {PREFIX + "GetRgnBox"} == contract_ids, "GDI declaration drift")
    require("GetRgnBox" not in counts, "GetRgnBox belongs to the state campaign")
    return {"schema": 1, "ids": sorted(exact), "exact": exact}


def observe(expected, trace):
    counts = Counter(PREFIX + name for name in trace.splitlines())
    if counts != expected:
        delta = {key: (expected.get(key), counts[key]) for key in counts.keys() | expected.keys()
                 if counts[key] != expected.get(key)}
        raise ValueError(f"GDI expected/observed call count mismatch {delta}")
    return {"schema": 1, "observations": [
        {"id": key, "kind": "scenario", "calls": counts[key]} for key in sorted(counts)
    ]}


def check():
    for malformed in ("", "A\n", "A\nA\nA\n", "A\nA\nB\n"):
        try:
            observe({PREFIX + "A": 2}, malformed)
        except ValueError:
            continue
        raise AssertionError("accepted malformed event trace")
    if shutil.which("rustc"):
        with tempfile.TemporaryDirectory() as work:
            exe = Path(work) / "gdi-tests.exe"
            subprocess.run(["rustc", "--edition=2024", "--test", "src/checks.rs", "-o", exe],
                           cwd=HERE, check=True)
            subprocess.run([exe], check=True)
    else:
        print("rustc unavailable, portable Rust oracle tests skipped")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--cross", action="store_true")
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.native and (sys.platform != "win32" or not args.output):
        parser.error("--native needs Windows and --output PATH")
    if args.output and not args.native:
        parser.error("--output requires --native")
    if args.native:
        args.output.unlink(missing_ok=True)
    manifest = plan()
    expected = manifest["exact"]
    print(f"GDI plans {len(expected)} functions and {sum(expected.values())} calls", flush=True)
    if args.plan:
        args.plan.write_text(json.dumps(manifest), encoding="utf-8")
    if args.check:
        check()
    if args.cross:
        subprocess.run(["cargo", "check", "--locked", "--target", "x86_64-pc-windows-gnu"],
                       cwd=HERE, check=True)
    if args.native:
        worker = subprocess.run(["cargo", "run", "--quiet", "--locked"], cwd=HERE, check=True,
                                text=True, stdout=subprocess.PIPE, timeout=600)
        result = observe(expected, worker.stdout)
        args.output.write_text(json.dumps(result), encoding="utf-8")


if __name__ == "__main__":
    main()
