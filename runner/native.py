#!/usr/bin/env python3
"""Run Windows campaigns and reconcile observed calls with the complete survey."""
import argparse
from collections import Counter
import csv
import json
import os
from pathlib import Path
import platform
import re
import runpy
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
META = ROOT / "metadata"
SCRIPTS = ROOT / "scripts"
sys.path.insert(0, str(SCRIPTS))
CHECK = runpy.run_path(str(SCRIPTS / "check-report.py"))
require, read = CHECK["require"], CHECK["read_json"]
SUITES = ("properties", "icu", "gdiplus", "state", "wdk", "winrt", "values", "gdi", "nls", "address", "paths", "sync")
# Known intersections with wincheck. Preserve campaign-specific evidence and
# count each declaration once, even when two different oracles exercise it.
SHARED = {
    "icu": {"windows::Win32::Globalization::ucol_" + key + "Order"
            for key in ("primary", "secondary", "tertiary")},
    "address": {"windows::Win32::Networking::WinSock::" + key
                for key in ("htons", "ntohs", "htonl", "ntohl")},
    "sync": {"windows::Win32::System::Threading::Get" + key
             for key in ("ActiveProcessorCount", "MaximumProcessorCount", "CurrentProcessorNumber",
                         "ActiveProcessorGroupCount", "MaximumProcessorGroupCount")},
}
KINDS = {"contract", "scenario", "domain"}


def properties_plan():
    flags = read(META / "flags.json")
    rows = read(META / "testability.json")["contracts"]
    cases = {item["id"]: 10000 if item["backend"] == "wincheck" else 543
             for item in rows if item["backend"] in {"wincheck", "automation"}}
    cases.update({t["path"] + "::" + method: 512
                  for t in flags["types"] for method in flags["methods"]})
    return {"schema": 1, "ids": sorted(cases), "exact": cases}


def properties(tmp, build):
    observations = []
    for name, cmd in [
        ("automation", ["cargo", "test", "--locked", "--workspace", "--features", "automation-tests"]),
        ("flags", [sys.executable, "scripts/test-flags.py"]),
    ]:
        log = tmp / (name + ".jsonl")
        subprocess.run(cmd, check=True, cwd=ROOT, env=dict(os.environ, WC_OBSERVATIONS=str(log)))
        observations.extend(json.loads(line, object_pairs_hook=CHECK["unique_object"])
                            for line in log.read_text(encoding="utf-8").splitlines())
    subprocess.run(["cargo", "build", "--locked", "--release", "-p", "windows-creusot-test"],
                   check=True, cwd=ROOT)
    path = ROOT / "windows.json"
    path.unlink(missing_ok=True)
    subprocess.run([ROOT / "target/release/wincheck.exe", "--cases", "10000", "--seed", "42",
                    "--out", path, "--expect-build", str(build)], check=True, cwd=ROOT)
    report = read(path)
    print(CHECK["validate"](report, build))
    observations.extend({"id": r["api"], "calls": r["calls"], "kind": "contract"}
                        for r in report["contracts"])
    return {"schema": 1, "observations": observations}


def driver(suite, shard=None):
    if suite == "winrt":
        script = SCRIPTS / "winrt_values.py"
    else:
        script = HERE / suite / "run.py"
    return [sys.executable, str(script)] + (["--shard", shard] if shard else [])


def plan(suite, shard=None, build=None):
    if suite == "properties":
        return properties_plan()
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "plan.json"
        subprocess.run(driver(suite, shard) + ["--plan", path], check=True, cwd=ROOT)
        p = read(path)
        # Some server images lack the newer ICU trie entry points. The
        # executable must still check every available export.
        if suite == "icu" and build == 20348:
            possible = {"ucpmap_getRange", "ucptrie_getRange", "umutablecptrie_getRange"}
            p["optional"] = [k for k in p["ids"] if k.split("::")[-1] in possible]
            p["ids"] = sorted(set(p["ids"]) - set(p["optional"]))
        return p


def index_plan(p):
    CHECK["expect"](p, "plan", schema=1)
    ids, optional = p["ids"], p.get("optional", [])
    require(isinstance(ids, list) and ids and isinstance(optional, list), "empty or malformed plan")
    keys = ids + optional
    require(all(isinstance(k, str) and k.startswith("windows::") for k in keys)
            and len(set(keys)) == len(keys), "invalid or overlapping plan IDs")
    if "kinds" in p:
        require(p["kinds"].keys() == set(keys) and set(p["kinds"].values()) <= KINDS,
                "inconsistent evidence kinds")
    exact = p.get("exact", {})
    require(exact.keys() <= set(keys) and all(type(n) is int and n > 0 for n in exact.values()),
            "invalid call budget")
    return set(ids), set(optional)


def validate(suite, p, obj):
    mandatory, optional = index_plan(p)
    CHECK["expect"](obj, suite, schema=1)
    rows, skipped = obj["observations"], obj.get("skipped", [])
    require(isinstance(rows, list) and isinstance(skipped, list), "expected arrays")
    remaining = mandatory | optional
    for row in rows:
        fields = {"id", "calls", "kind"}
        if suite == "gdiplus":
            fields.add("successes")
        require(isinstance(row, dict) and row.keys() == fields, f"{suite}: invalid observation fields")
        key, n, kind = row["id"], row["calls"], row["kind"]
        require(key in remaining, f"{suite}: unexpected or repeated observation {key}")
        require(type(n) is int and n > 0 and n == p.get("exact", {}).get(key, n),
                f"{key}: wrong invocation count {n!r}")
        require(kind in KINDS, f"unknown evidence for {key}")
        if suite == "winrt":
            require(kind == p["kinds"][key], f"{key}: wrong WinRT evidence")
        if suite == "gdiplus":
            require(type(row["successes"]) is int and 0 <= row["successes"] <= n,
                    f"{key}: invalid number of successful GDI+ calls")
        if suite in ("properties", "icu", "values", "gdiplus"):
            require(kind == "contract", f"{key}: expected contract monitor")
        if suite in ("state", "wdk", "gdi", "nls", "address", "paths", "sync"):
            expected = "domain" if key.endswith(("::RtlRandom", "::RtlRandomEx")) else "scenario"
            require(kind == expected, f"{key}: expected {expected}")
        remaining.remove(key)
    for row in skipped:
        require(isinstance(row, dict) and row.keys() == {"id", "reason"}, f"{suite}: invalid skip fields")
        key, reason = row["id"], row["reason"]
        require(key in optional and key in remaining and isinstance(reason, str) and reason.strip(),
                f"{suite}: invalid skip {key}")
        if suite == "winrt":
            require(re.fullmatch(r"WinML fixture HRESULT 0x[89A-F][0-9A-F]{7}", reason),
                    f"{key}: invalid WinML skip reason")
        if suite == "icu":
            require(reason.startswith("missing Windows ICU export "), f"{key}: no import evidence")
        remaining.remove(key)
    require(not remaining, f"{suite}: missing observations {sorted(remaining)[:4]}")
    return rows, skipped


def run(suite, build, commit, dest, shard=None):
    require(sys.platform == "win32" and sys.maxsize == (1 << 63) - 1
            and platform.machine().lower() in {"amd64", "x86_64"}, "requires x64 Windows")
    version = sys.getwindowsversion()
    require(version.build == build and version.major == 10 and version.product_type == 3,
            f"expected Windows Server build {build}, got {version}")
    require(not shard or suite == "values", "only values can be sharded")
    dest.mkdir(exist_ok=True, parents=True)
    suffix = "-" + shard.replace("/", "-") if shard else ""
    target = dest / f"{suite}{suffix}.native.json"
    target.unlink(missing_ok=True)
    p = plan(suite, shard, build)
    with tempfile.TemporaryDirectory() as tmp:
        if suite == "properties":
            obj = properties(Path(tmp), build)
        else:
            report = Path(tmp) / "report.json"
            subprocess.run(driver(suite, shard) + ["--native", "--output", report], cwd=ROOT,
                           check=True, env=dict(os.environ, WC_WINDOWS_BUILD=str(build)))
            obj = read(report)
    rows, skips = validate(suite, p, obj)
    print(f"{suite}: {len(rows)} observed targets, {sum(r['calls'] for r in rows)} calls, {len(skips)} unavailable")
    target.write_text(json.dumps(dict(obj, suite=suite, shard=shard, build=build, commit=commit,
                                     arch="x86_64", os="windows")), encoding="utf-8")


def inventory():
    import projection
    items = []
    files, totals = projection.outputs(lambda key, mode: items.append((key, mode)))
    for path, content in files.items():
        require(path.read_text(encoding="utf-8") == content, f"stale projection {path}")
    require(len(items) == totals["declared"] == 94510, "survey changed")
    # Keep duplicate architecture-specific declarations as separate rows. A
    # single x64 observation must never be broadcast to multiple declarations.
    return items


def auxiliary():
    """Trait implementations and core methods have their own denominator."""
    import projection
    import winrt_values
    rows = []
    with (META / "windows-inventory.csv").open() as f:
        for module in csv.DictReader(f):
            path = projection.OUT / "generated" / (module["feature"] + ".rs")
            if not path.exists():
                continue
            pattern = r"^((?:#\[cfg\([^\n]*\)\]\n)*)(scalar|pointer|copy_value)!\((\w+)\);$"
            for guard, tag, name in re.findall(pattern, path.read_text(encoding="utf-8"), re.M):
                key = module["namespace"] + "::" + name
                # Preserve raw declarations in the denominator, but associate x64
                # observations exclusively with the x64 definition.
                inactive = guard and '"x86_64"' not in guard
                suffix = " (other architecture)" if inactive else ""
                rows.append((key + "::clone", "clone" + suffix))
                if tag in {"scalar", "pointer"}:
                    rows.append((key + "::default", "default" + suffix))
    require(len(rows) == 52337, "unexpected projected trait inventory")
    for key in re.findall(r"^    release!\(([\w:]+)\);$",
                          (projection.OUT / "values.rs").read_text(), re.M):
        rows.append((key + "::free", "free"))
    flags = read(META / "flags.json")
    rows.extend((t["path"] + "::" + op, "flag operator") for t in flags["types"]
                for op in flags["methods"] if op != "contains")
    rows.extend((f"windows::core::{ty}::{name}", "bridge")
                for ty, names in winrt_values.BRIDGE_NAMES.items() for name in names)
    rows.append(("windows::core::BOOL::as_bool", "status"))
    rows.extend((f"windows::core::{ty}::{op}", "status")
                for ty in ("HRESULT", "WIN32_ERROR", "NTSTATUS") for op in ("is_ok", "is_err"))
    require(len(rows) == 57411, "unexpected auxiliary inventory")
    return rows


def check_plans(items, extra, plans):
    surveyed = Counter(key for key, _ in items)
    traits = Counter(key for key, mode in extra if not mode.endswith("(other architecture)"))
    claimed = set()
    for suite, p in plans.items():
        required, optional = index_plan(p)
        print(f"{suite}: {len(required)} required, {len(optional)} optional")
        require(claimed.intersection(required | optional) == SHARED.get(suite, set()),
                f"unexpected overlap in {suite}")
        claimed.update(required | optional)
    unknown = [k for k in claimed if surveyed[k] + traits[k] != 1]
    require(not unknown, f"unknown or ambiguous targets {sorted(unknown)[:3]}")
    return len(claimed.intersection(surveyed)), len(claimed.intersection(traits))


def merge(source, build, commit, plans):
    groups = {suite: {"schema": 1, "observations": [], "skipped": []} for suite in plans}
    parts = set()
    for path in sorted(source.rglob("*.native.json")):
        obj = read(path)
        CHECK["expect"](obj, str(path), schema=1, build=build, commit=commit, os="windows", arch="x86_64")
        suite, shard = obj["suite"], obj["shard"]
        require(suite in plans and (suite, shard) not in parts, f"{path}: unexpected suite or duplicate")
        require(shard is None or suite == "values", f"{path}: unexpected shard")
        parts.add((suite, shard))
        require(isinstance(obj.get("observations"), list) and obj["observations"]
                and isinstance(obj.get("skipped", []), list), f"{path}: empty or malformed artifact")
        for field in ("observations", "skipped"):
            groups[suite][field].extend(obj.get(field, []))
    evidence = {}
    for suite, p in plans.items():
        rows, skips = validate(suite, p, groups[suite])
        for row in [*rows, *skips]:
            key = row["id"]
            if key in evidence:
                prev = evidence[key]
                require(key in SHARED.get(suite, set()) and prev["suite"] == "properties"
                        and prev["kind"] == "contract" and "calls" in row, f"duplicate claim {key}")
                prev["by_suite"] = {"properties": {"calls": prev["calls"], "kind": prev["kind"]},
                                    suite: {"calls": row["calls"], "kind": row["kind"]}}
                prev["calls"] += row["calls"]
                prev["suite"] = "properties+" + suite
            else:
                evidence[key] = dict(row, suite=suite)
    return evidence


def summarize(items, evidence, out, build, commit, extra):
    counts = Counter(k for k, _ in items)
    modes = Counter()
    surveyed = []
    rest = dict(evidence)
    for key, mode in items:
        observation = rest.pop(key, {})
        require(not observation or counts[key] == 1, f"ambiguous declaration {key}")
        kind = observation.get("kind", "unavailable" if observation else "untested")
        modes[mode, kind] += 1
        surveyed.append((key, mode, kind, observation.get("suite", ""), observation.get("calls", 0),
                         observation.get("reason", "")))
    out.mkdir(exist_ok=True, parents=True)
    with (out / "declarations.csv").open("w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow(["id", "specification", "evidence", "suite", "calls", "skip_reason"])
        writer.writerows(surveyed)
    with (out / "auxiliary.csv").open("w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow(["id", "specification", "evidence", "suite", "calls"])
        for key, mode in extra:
            row = {} if mode.endswith("(other architecture)") else rest.get(key, {})
            writer.writerow([key, mode, row.get("kind", "untested"), row.get("suite", ""), row.get("calls", 0)])
    by_kind = Counter(r[2] for r in surveyed)
    calls = sum(r[4] for r in surveyed)
    observed = sum(by_kind[k] for k in KINDS)
    aux = sum("calls" in r for r in rest.values())
    aux_calls = sum(r.get("calls", 0) for r in rest.values())
    lines = [f"### Native conformance on Windows Server {build} x64", "",
             f"{observed:,} of {len(items):,} surveyed declarations exercised in {calls:,} calls.",
             f"Separately checked {aux:,} of {len(extra):,} trait and core operations in {aux_calls:,} calls.",
             f"Survey evidence includes {by_kind['contract']:,} predicate checks by target, "
             f"{by_kind['scenario']:,} independent scenario targets and {by_kind['domain']:,} input-only targets.",
             "", "| Specification | Predicate checked | Scenario | Input only | Unavailable | Untested |",
             "|---|---:|---:|---:|---:|---:|"]
    for mode in sorted({m for m, k in modes}):
        lines.append("| " + mode + " | " + " | ".join(f"{modes[mode, k]:,}" for k in
                     ("contract", "scenario", "domain", "unavailable", "untested")) + " |")
    lines.extend(["", "Counts reflect finite observations, including Rust binding methods. "
                  "A successful scenario does not establish every contract clause."])
    report = {"schema": 1, "build": build, "commit": commit, "arch": "x86_64",
              "declarations": len(items), "surveyed_calls": calls, "surveyed_by_kind": by_kind,
              "auxiliary_observed": aux, "auxiliary_total": len(extra), "auxiliary_calls": aux_calls,
              "evidence": list(evidence.values())}
    (out / "native.json").write_text(json.dumps(report), encoding="utf-8")
    print("\n".join(lines))
    if os.getenv("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
            print("\n".join(lines), file=f)
    return (by_kind["contract"] == len(items) and aux == len(extra)
            and all(r["kind"] == "contract" for r in rest.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--suite", choices=SUITES)
    mode.add_argument("--merge", type=Path)
    mode.add_argument("--plan", action="store_true")
    parser.add_argument("--build", type=int)
    parser.add_argument("--commit", default=os.getenv("GITHUB_SHA"))
    parser.add_argument("--dest", type=Path, default=Path("runs"))
    parser.add_argument("--shard")
    parser.add_argument("--require-complete", action="store_true")
    args = parser.parse_args()
    if args.require_complete and not args.merge:
        parser.error("--require-complete needs --merge")
    if not args.plan and (not args.build or not re.fullmatch("[a-f0-9]{40}", args.commit or "")):
        parser.error("provide --build and --commit (or GITHUB_SHA)")
    if args.suite:
        run(args.suite, args.build, args.commit, args.dest.resolve(), args.shard)
        return
    plans = {suite: plan(suite, build=args.build) for suite in SUITES}
    items, extra = inventory(), auxiliary()
    n, m = check_plans(items, extra, plans)
    if args.plan:
        print(f"{n} surveyed and {m} auxiliary targets planned. No calls made.")
        return
    evidence = merge(args.merge, args.build, args.commit, plans)
    complete = summarize(items, evidence, args.dest, args.build, args.commit, extra)
    require(complete or not args.require_complete, "incomplete native predicate coverage")


if __name__ == "__main__":
    main()
