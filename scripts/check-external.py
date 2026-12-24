#!/usr/bin/env python3
"""Audit proof-only specs and optionally check all Win32 calls in a fresh Creusot client."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "metadata/external.json"
NIGHTLY = "+nightly-2026-10-26"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def generate():
    native = json.loads((ROOT / "metadata/bindings.json").read_text())
    files = sorted({api["contract"] for api in native["apis"]})
    data = json.loads(subprocess.check_output(
        ["cargo", "run", "--quiet", "--locked", "--example", "external", "--", *files],
        cwd=ROOT, text=True,
    ))
    apis = data["apis"]
    counts = Counter(api["id"] for api in apis)
    duplicates = [name for name, count in counts.items() if count > 1]
    require(not duplicates, f"duplicate external contracts: {duplicates}")
    generated = {api["id"] for api in apis if api["feature"] == "all-contracts"}
    require(generated == {api["id"] for api in native["apis"]}, "native inventory mismatch")
    external = [api for api in apis if api["feature"] != "all-contracts"]
    files = {path.relative_to(ROOT).as_posix()
             for path in (ROOT / "specs/src/external").rglob("*.rs")
             if path != ROOT / "specs/src/external/mod.rs"}
    included = {api["contract"] for api in external}
    require(files and files == included, f"external/mod.rs file mismatch: {sorted(files ^ included)}")
    features = tomllib.loads((ROOT / "specs/Cargo.toml").read_text())["features"]
    require(set(features["all-external"]) == {api["feature"] for api in external},
            "all-external must select every proof-only domain")
    snapshot = {key: native[key] for key in ("package", "version", "revision")}
    snapshot["apis"] = sorted(external, key=lambda a: a["id"])
    return snapshot, data


def translate(work, source):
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
windows-creusot = {{ path = {json.dumps(str(ROOT / "specs"))}, default-features = false, features = ["all-external", "all-contracts"] }}
""")
    (work / "src").mkdir()
    (work / "src/lib.rs").write_text(source)
    env = os.environ.copy()
    sysroot = subprocess.check_output(["rustc", NIGHTLY, "--print", "sysroot"], text=True).strip()
    env["LD_LIBRARY_PATH"] = f"{sysroot}/lib:{env.get('LD_LIBRARY_PATH', '')}"
    if shutil.which("creusot-rustc"):
        env.setdefault("CREUSOT_RUSTC", shutil.which("creusot-rustc"))
    env["CARGO_TARGET_DIR"] = str(work / "target")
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
            require(path.endswith(api["contract"]), f"{name}: unexpected {kind} source {path}")


def consumer(data):
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="win32-calls-", dir=ROOT / "target") as directory:
        work = Path(directory)
        translate(work, data["source"])
        goals = {p.stem: p for p in (work / "out").rglob("probe_*.coma")}
        for i, api in enumerate(data["apis"]):
            probe = f"probe_{i}"
            require(probe in goals, f"{api['id']}: missing downstream Coma goal")
            inspect_goal(goals[probe].read_text(), probe, api)
    print(f"Checked downstream attachment for {len(data['apis'])} Windows functions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh metadata/external.json")
    parser.add_argument("--consumer", action="store_true", help="check imported pre/postconditions")
    args = parser.parse_args()
    snapshot, data = generate()
    rendered = json.dumps(snapshot, indent=2) + "\n"
    if not args.write and SNAPSHOT.read_text() != rendered:
        raise SystemExit("external contract inventory drift: review and regenerate with --write")
    entries = snapshot["apis"]
    print(f"Additional external functions: {len(entries)}; clauses: "
          f"{sum(len(a['requires']) for a in entries)} requires, "
          f"{sum(len(a['ensures']) for a in entries)} ensures")
    if args.consumer:
        consumer(data)
    if args.write:
        SNAPSHOT.write_text(rendered)


if __name__ == "__main__":
    main()
