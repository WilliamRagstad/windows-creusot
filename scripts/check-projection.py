#!/usr/bin/env python3
"""Translate per-namespace projection contracts in bounded, reproducible batches."""
import argparse
import csv
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
NIGHTLY = "+nightly-2026-10-26"


def batches():
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, features = audit["packages"]()
    root = Path(package["manifest_path"]).parent / "src/Windows"
    with (ROOT / "metadata/windows-inventory.csv").open() as f:
        sizes = {r["feature"]: root.joinpath(*r["namespace"].split("::")[1:], "mod.rs").stat().st_size
                 for r in csv.DictReader(f)}

    def closure(gate):
        dependencies = set()
        queue = [name.split("/")[1] for name in features["projection-" + gate]
                 if name.startswith("windows/")]
        while queue:
            dep = queue.pop()
            if dep not in dependencies:
                dependencies.add(dep)
                queue.extend(package["features"][dep])
        return dependencies

    todo = {}
    with (ROOT / "metadata/projection.csv").open() as f:
        for r in csv.DictReader(f):
            count = sum(int(r[k]) for k in ("trait_contracts", "hresult", "nullable", "last_error", "interface", "inputs", "constructors", "bounded"))
            if count:
                todo[r["feature"]] = (count, closure(r["feature"]))
    seen = set()
    for gate, (count, deps) in todo.items():
        if gate in seen:
            continue
        batch = [gate]
        seen.add(gate)
        deps = deps.copy()
        for other, (n, related) in todo.items():
            if other in seen or count + n > 2200:
                continue
            if sum(sizes[g] for g in deps | related) > 3_000_000:
                continue
            if len(batch) >= 24:
                break
            deps |= related
            seen.add(other)
            batch.append(other)
            count += n
        yield batch, count, sum(sizes[g] for g in deps)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--batch", action="append", type=int)
    parser.add_argument("--shard", help="one-based index/total")
    args = parser.parse_args()
    groups = list(batches())
    if args.batch and not set(args.batch) <= set(range(len(groups))):
        parser.error("unknown batch")
    index, total = map(int, args.shard.split("/")) if args.shard else (1, 1)
    if not 1 <= index <= total:
        parser.error("invalid shard")
    env = os.environ.copy()
    env.setdefault("CARGO_PROFILE_DEV_DEBUG", "0")
    env.setdefault("CARGO_INCREMENTAL", "0")
    env.setdefault("CARGO_TARGET_DIR", str(ROOT / "target/surface"))
    out = Path(env["CARGO_TARGET_DIR"]) / "projection-logs"
    if not args.list:
        sysroot = subprocess.check_output(["rustc", NIGHTLY, "--print", "sysroot"], text=True).strip()
        env["LD_LIBRARY_PATH"] = f"{sysroot}/lib:{env.get('LD_LIBRARY_PATH', '')}"
        if shutil.which("creusot-rustc"):
            env.setdefault("CREUSOT_RUSTC", shutil.which("creusot-rustc"))
        out.mkdir(parents=True, exist_ok=True)
    failed = []
    for i, (batch, count, size) in enumerate(groups):
        if i % total != index - 1 or (args.batch and i not in args.batch):
            continue
        print(i, count, size, ",".join(batch), flush=True)
        if args.list:
            continue
        log = out / f"{i}.log"
        start = time.monotonic()
        with log.open("wb") as file:
            run = subprocess.run(
                ["cargo", NIGHTLY, "creusot", "--only", "coma", "--span-mode", "off",
                 "--output-dir", str(out / "goals"), "-p", "windows-creusot", "--", "--locked",
                 "--target", "x86_64-pc-windows-gnu", "--features",
                 ",".join("projection-" + k for k in batch)],
                cwd=ROOT, env=env, stdout=file, stderr=subprocess.STDOUT)
        if run.returncode:
            failed.append(i)
            print("".join(s for s in log.read_text().splitlines(True) if " WARN " not in s)[-2500:],
                  file=sys.stderr, flush=True)
        print(f"batch {i}: exit {run.returncode} in {time.monotonic() - start:.1f} s", flush=True)
    if failed:
        raise SystemExit(f"Failed batches {failed}")


if __name__ == "__main__":
    main()
