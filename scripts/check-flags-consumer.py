#!/usr/bin/env python3
"""Check every flag method in a fresh external Creusot 0.16 consumer."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
NIGHTLY = "+nightly-2026-10-26"
TARGET = "x86_64-pc-windows-gnu"

# No duplicate postconditions in the consumer. Each goal must get its
# contract from the external dependency. The two assignments check prophecy.
PROBES = {
    "contains": ("(a: F, b: F) -> bool { a.contains(b) }",
                 "result = (Word.bw_and self.f0 other.f0 = other.f0)"),
    "bitor": ("(a: F, b: F) -> F { a | b }",
              "result.f0 = Word.bw_or self.f0 other.f0"),
    "bitand": ("(a: F, b: F) -> F { a & b }",
               "result.f0 = Word.bw_and self.f0 other.f0"),
    "not": ("(a: F) -> F { !a }",
            "result.f0 = Word.bw_not self.f0"),
    "bitor_assign": ("(a: &mut F, b: F) { *a |= b; }",
                     "self.final.f0 = Word.bw_or self.current.f0 other.f0"),
    "bitand_assign": ("(a: &mut F, b: F) { *a &= b; }",
                      "self.final.f0 = Word.bw_and self.current.f0 other.f0"),
}


def generate(work, types):
    """Reuse the pinned external consumer lockfile in an isolated workspace."""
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
windows-creusot = {{ path = {json.dumps(str(ROOT / "specs"))}, default-features = false, features = {json.dumps(sorted({t["feature"] for t in types}))} }}
""")
    source = [
        "#![deny(creusot::contractless_external_function)]",
        "use creusot_std as _;",
        "use windows_creusot as _;",
    ]
    for i, record in enumerate(types):
        path = record["path"]
        if not re.fullmatch(r"windows::Win32(?:::[A-Za-z_][A-Za-z0-9_]*)+", path):
            raise ValueError(f"invalid binding path {path!r}")
        source.append(f"pub mod flag{i} {{ use {path} as F;")
        source.extend(f"pub fn check_{name}{body}" for name, (body, _) in PROBES.items())
        source.append("}")
    (work / "src").mkdir()
    (work / "src/lib.rs").write_text("\n".join(source) + "\n")


def translate(work):
    env = os.environ.copy()
    sysroot = subprocess.check_output(["rustc", NIGHTLY, "--print", "sysroot"], text=True).strip()
    env["LD_LIBRARY_PATH"] = f"{sysroot}/lib:{env.get('LD_LIBRARY_PATH', '')}"
    if shutil.which("creusot-rustc"):
        env.setdefault("CREUSOT_RUSTC", shutil.which("creusot-rustc"))
    # A fresh directory prevents cached caller goals from hiding a lost contract.
    env["CARGO_TARGET_DIR"] = str(work / "target")
    subprocess.run(
        ["cargo", NIGHTLY, "creusot", "--only", "coma", "--output-dir", str(work / "out"),
         "--", "--locked", "--target", TARGET],
        cwd=work, env=env, check=True,
    )


def coma_type(name):
    # Creusot 0.16 lowercase_prefix("t_", name) leaves a leading _ unchanged.
    return ("t_" if name[0].isupper() else "") + name


def inspect_goals(work, types):
    goals = {p.parent.name + "/" + p.stem: p for p in (work / "out").rglob("check_*.coma")}
    for i, record in enumerate(types):
        path, rep = record["path"], record["repr"]
        if not re.fullmatch(r"[iu](8|16|32|64)", rep):
            raise ValueError(f"unsupported representation {rep!r}")
        ir_type = ("UInt" if rep[0] == "u" else "Int") + rep[1:]
        type_name = path.split("::")[-1]
        for name, (_, formula) in PROBES.items():
            goal = goals.get(f"flag{i}/check_{name}")
            if goal is None:
                raise ValueError(f"{path}::{name} has no downstream goal")
            body = goal.read_text()
            if f"type {coma_type(type_name)} =" not in body:
                raise ValueError(f"{goal}: unexpected argument type for {path}")
            # Compare the callee postcondition, omitting source spans and layout
            # while retaining the signedness, word width and operand order.
            clause = re.search(r"\[@expl:" + name + r" ensures\]\s+\[%#[^\]]+\]([^}]+)", body)
            expected = formula.replace("Word", ir_type)
            if not clause or " ".join(clause[1].split()) != expected:
                raise ValueError(f"{path}::{name} missing expected postcondition {expected}")


def main():
    inventory = json.loads((ROOT / "metadata/flags.json").read_text())
    types = inventory["types"]
    if sorted(inventory["methods"]) != sorted(PROBES):
        raise SystemExit("external flag methods do not match consumer probes")
    if len({item["path"] for item in types}) != len(types):
        raise SystemExit("duplicate type in flags inventory")
    if len(types) * len(PROBES) < 1000:
        raise SystemExit("fewer than 1000 external flag contracts")
    # Build disjoint subsets to keep the size of the upstream windows crate bounded.
    features = tomllib.loads((ROOT / "runner/Cargo.toml").read_text())["features"]
    checked = []
    (ROOT / "target").mkdir(exist_ok=True)
    for shard in features["flag-tests"]:
        batch = [t for t in types if "windows-creusot/" + t["feature"] in features[shard]]
        print(f"Translating {shard} ({len(batch)} types)", flush=True)
        with tempfile.TemporaryDirectory(prefix="flag-consumer-", dir=ROOT / "target") as directory:
            work = Path(directory)
            generate(work, batch)
            translate(work)
            inspect_goals(work, batch)
        checked.extend(t["path"] for t in batch)
    if sorted(checked) != sorted(t["path"] for t in types):
        raise SystemExit("flag consumer shards did not cover each type once")
    print(f"Checked {len(types) * len(PROBES)} imported method contracts on {len(types)} Windows types")


if __name__ == "__main__":
    main()
