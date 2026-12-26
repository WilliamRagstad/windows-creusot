#!/usr/bin/env python3
"""Audit every Windows function contract and optionally check all calls in a fresh Creusot client."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "metadata/contracts.json"
NIGHTLY = "+nightly-2026-10-26"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate_catalog(apis, files, features):
    """Audit the captured declarations independently of their testability."""
    counts = Counter(api["id"] for api in apis)
    duplicates = [name for name, count in counts.items() if count > 1]
    require(not duplicates, f"duplicate external contracts: {duplicates}")
    included = {api["contract"] for api in apis}
    require(files and files == included, f"catalog file mismatch: {sorted(files ^ included)}")

    def enabled(feature):
        selected, queue = set(), [feature]
        while queue:
            item = queue.pop()
            if item not in selected:
                selected.add(item)
                queue.extend(features.get(item, []))
        return selected

    selected = enabled("all-contracts")
    domains = {name: enabled(name) for name in {api["feature"] for api in apis}}
    for api in apis:
        name, feature = api["id"], api["feature"]
        namespace = name.split("::")[:-1]
        require(namespace[0] == "windows" and namespace[1] in {"Win32", "Wdk"},
                f"{name}: expected Win32 or Wdk free function")
        require(Path(api["contract"]).parent == Path("specs/src", *namespace),
                f"{name}: namespace mismatch in {api['contract']}")
        require(feature in features and feature in selected,
                f"{name}: {feature} must be selected by all-contracts")
        binding = "windows/" + "_".join(namespace[1:])
        require(binding in domains[feature], f"{name}: {feature} must select {binding}")


def generate():
    data = json.loads(subprocess.check_output(
        ["cargo", "run", "--quiet", "--locked", "--example", "external"],
        cwd=ROOT, text=True,
    ))
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, features = audit["packages"]()
    files = {path.relative_to(ROOT).as_posix()
             for family in ("Win32", "Wdk")
             for path in (ROOT / "specs/src/windows" / family).rglob("*.rs")}
    validate_catalog(data["apis"], files, features)
    snapshot = {
        "package": package["name"],
        "version": package["version"],
        "revision": audit["vcs_info"](package)["git"]["sha1"],
        "apis": sorted(data["apis"], key=lambda a: a["id"]),
    }
    return snapshot, data


def translate(work, source, features, target):
    shutil.copyfile(ROOT / "tests/consumer/Cargo.lock", work / "Cargo.lock")
    (work / "Cargo.toml").write_text(f"""
[package]
name = "win32-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]
resolver = "3"

[dependencies]
creusot-std = "=0.16.0"
windows = "=0.101.0"
windows-creusot = {{ path = {json.dumps(str(ROOT / "specs"))}, default-features = false, features = {json.dumps(features)} }}
""")
    (work / "src").mkdir()
    (work / "src/lib.rs").write_text(source)
    env = os.environ.copy()
    sysroot = subprocess.check_output(["rustc", NIGHTLY, "--print", "sysroot"], text=True).strip()
    env["LD_LIBRARY_PATH"] = f"{sysroot}/lib:{env.get('LD_LIBRARY_PATH', '')}"
    if shutil.which("creusot-rustc"):
        env.setdefault("CREUSOT_RUSTC", shutil.which("creusot-rustc"))
    env["CARGO_TARGET_DIR"] = str(target)
    subprocess.run(
        ["cargo", NIGHTLY, "creusot", "--only", "coma", "--output-dir", str(work / "out"),
         "--", "--locked", "--target", "x86_64-pc-windows-gnu"],
        cwd=work, env=env, check=True,
    )


def inspect_goal(body, probe, api):
    """Require a real downstream call and each individually attributed contract clause."""
    name = api["id"].split("::")[-1]
    # Param<T> type parameters appear as suffixes in both Coma identifiers.
    match = re.search(rf"^let {re.escape(probe)}((?:_\w+)?) ", body, re.M)
    require(match, f"{probe}: missing caller for {name}")
    declaration, caller = body[:match.start()], body[match.end():]
    symbol = re.escape(("f_" if name[0].isupper() else "") + name + match[1])
    call = re.search(rf"\bs\d+\s*=\s*({symbol})\s+\[%#", caller)
    require(call, f"{probe}: missing call to {name}")
    require(f"\nlet {call[1]} " in declaration, f"{probe}: no callee for {name}")
    spans = dict(re.findall(r'^let%span (\S+) = "([^"]+)"', declaration, re.M))
    for kind in ("requires", "ensures"):
        # A combined VC or type invariant can carry the same outer explanation
        # as an unnumbered clause. Count only spans from the original spec file.
        labels = re.findall(rf"\[@expl:{re.escape(name)} {kind}(?: #(\d+))?\]\s+\[%#([^\]]+)\]",
                            declaration)
        n = len(api[kind])
        expected = [""] * n if n <= 1 else [str(i) for i in range(n)]
        require([i for i, _ in labels] == expected, f"{name}: expected {n} imported {kind}, got {labels}")
        for _, span in labels:
            path = spans.get(span, "").replace("\\", "/")
            require(path == api["contract"] or path.endswith("/" + api["contract"]),
                    f"{name}: unexpected {kind} source {path}")


def shards(entries):
    """Keep distinct binding sets independent. A new domain always enters the audit."""
    groups = {}
    for api in entries:
        name = api["feature"]
        group = (name if name.startswith(("proof-handles-", "wdk-", "proof-win32-"))
                 else "baseline")
        groups.setdefault(group, set()).add(name)
    return {key: sorted(value) for key, value in groups.items()}


def consumer(data, selected=None):
    (ROOT / "target").mkdir(exist_ok=True)
    groups = shards(data["apis"])
    if selected:
        groups = {name: groups[name] for name in selected}
    inspected = set()
    with tempfile.TemporaryDirectory(prefix="win32-calls-", dir=ROOT / "target") as directory:
        for group, features in groups.items():
            batch = json.loads(subprocess.check_output(
                ["cargo", "run", "--quiet", "--locked", "--example", "external", "--", *features],
                cwd=ROOT, text=True))
            expected = [api for api in data["apis"] if api["feature"] in features]
            require(expected and batch["apis"] == expected, f"{group}: shard drift")
            work = Path(directory) / group
            work.mkdir()
            target = os.environ.get("WC_ATTACHMENT_TARGET", ROOT / "target" / "attachment-cache")
            translate(work, batch["source"], features, Path(target).resolve())
            goals = {p.stem: p for p in (work / "out").rglob("probe_*.coma")}
            for i, api in enumerate(expected):
                probe = f"probe_{i}"
                require(probe in goals, f"{api['id']}: missing downstream Coma goal")
                inspect_goal(goals[probe].read_text(), probe, api)
                require(api["id"] not in inspected, f"repeated probe: {api['id']}")
                inspected.add(api["id"])
            print(f"{group}: verified all {len(expected)} imported contracts", flush=True)
    if not selected:
        require(len(inspected) == len(data["apis"]), "incomplete downstream coverage")
    print(f"Checked downstream attachment for {len(inspected)} Windows functions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh metadata/contracts.json")
    parser.add_argument("--consumer", action="store_true", help="check imported pre/postconditions")
    parser.add_argument("--group", action="append", help="limit downstream checks to these feature batches")
    args = parser.parse_args()
    snapshot, data = generate()
    rendered = json.dumps(snapshot, indent=2) + "\n"
    if not args.write and SNAPSHOT.read_text() != rendered:
        raise SystemExit("Windows free-function inventory drift: review and regenerate with --write")
    entries = snapshot["apis"]
    print(f"Windows free functions: {len(entries)}; clauses: "
          f"{sum(len(a['requires']) for a in entries)} requires, "
          f"{sum(len(a['ensures']) for a in entries)} ensures")
    if args.consumer or args.group:
        consumer(data, args.group)
    if args.write:
        SNAPSHOT.write_text(rendered)


if __name__ == "__main__":
    main()
