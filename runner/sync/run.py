#!/usr/bin/env python3
"""Exercise private, unnamed synchronization primitives on native Windows."""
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
PREFIX = "windows::Win32::System::Threading::"
VARIABLE = {PREFIX + "GetActiveProcessorCount", PREFIX + "GetMaximumProcessorCount"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def plan():
    with tempfile.TemporaryDirectory() as work:
        state = Path(work) / "state.json"
        subprocess.run([sys.executable, HERE.parent / "state/run.py", "--plan", state], check=True)
        other = set(json.loads(state.read_text(encoding="utf-8"))["ids"])
    ledger = HERE.parents[1] / "metadata/contracts.json"
    declarations = {a["id"] for a in json.loads(ledger.read_text(encoding="utf-8"))["apis"]
                    if a["id"].startswith(PREFIX)}
    # No remote threads, multimedia scheduling, private namespaces or
    # looking up named objects that could be owned by another process.
    excluded = {PREFIX + n for n in (
        "CreateRemoteThread", "CreateRemoteThreadEx", "CreateBoundaryDescriptorA",
        "CreatePrivateNamespaceA", "AvSetMmThreadCharacteristicsA",
        "AvSetMmThreadCharacteristicsW", "AvSetMmMaxThreadCharacteristicsA",
        "AvSetMmMaxThreadCharacteristicsW", "OpenEventA", "OpenEventW",
        "OpenMutexW", "OpenSemaphoreW", "OpenWaitableTimerW",
    )}
    source = (HERE / "src/main.rs").read_text(encoding="utf-8")
    calls = {PREFIX + name for name in re.findall(r"event!\((\w+)\(", source)}
    required = declarations - other - excluded
    require(calls == required, "sync plan drift " + str(calls ^ required))
    require(not (calls & other), "duplicate state coverage")
    counts = {name: 1 for name in calls - VARIABLE}
    for key in counts:
        if key.startswith(PREFIX + "CreateMutex"):
            counts[key] = 2
        if key.startswith(PREFIX + "CreateSemaphore"):
            counts[key] = 3
    for op, times in {
        "GetThreadPriority": 2, "CreateEventA": 2, "CreateEventExA": 65,
        "SignalObjectAndWait": 2, "SleepEx": 2, "WaitForMultipleObjects": 4,
        "WaitForMultipleObjectsEx": 3,
        # Events, mutex recursion, semaphore state, waitable timers, local thread.
        "WaitForSingleObjectEx": 2 + 16 + 4 * sum(i + 5 for i in (0, 1, 3)) + 6 + 1,
    }.items():
        require(PREFIX + op in counts, op)
        counts[PREFIX + op] = times
    return {"schema": 1, "ids": sorted(calls), "exact": dict(sorted(counts.items()))}


def observe(expected, trace):
    counts = Counter(PREFIX + name for name in trace.splitlines())
    require(set(counts) == set(expected["ids"]), "unexpected or missing sync call")
    for key, n in expected["exact"].items():
        require(counts[key] == n, f"{key} expected {n}, observed {counts[key]}")
    # Once for ALL_PROCESSOR_GROUPS, once per active group.
    samples = {counts[name] for name in VARIABLE}
    require(len(samples) == 1 and min(samples) >= 2, "bad processor group sample")
    return {"schema": 1, "observations": [
        {"id": key, "kind": "scenario", "calls": counts[key]} for key in sorted(counts)
    ]}


def check(expected):
    for malformed in ("", "CreateEventA\n", "Unknown\n"):
        try:
            observe(expected, malformed)
        except ValueError:
            continue
        raise AssertionError("accepted malformed event trace")
    if shutil.which("rustc"):
        with tempfile.TemporaryDirectory() as work:
            exe = Path(work) / "sync-tests.exe"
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
    expected = plan()
    print(f"Synchronization plans {len(expected['ids'])} functions", flush=True)
    if args.plan:
        args.plan.write_text(json.dumps(expected), encoding="utf-8")
    if args.check:
        check(expected)
    if args.cross:
        subprocess.run(["cargo", "check", "--locked", "--target", "x86_64-pc-windows-gnu"],
                       cwd=HERE, check=True)
    if args.native:
        with tempfile.TemporaryDirectory() as work:
            worker = subprocess.run(["cargo", "run", "--quiet", "--locked", "--", work], cwd=HERE,
                                    check=True, text=True, stdout=subprocess.PIPE, timeout=600)
        result = observe(expected, worker.stdout)
        args.output.write_text(json.dumps(result), encoding="utf-8")


if __name__ == "__main__":
    main()
