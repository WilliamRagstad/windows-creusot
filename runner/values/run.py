"""Generate safe probes from the locked Clone, Default and is_invalid specifications."""
import argparse
import csv
import json
import os
import platform
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "specs/src/projection"
sys.path.insert(0, str(ROOT / "scripts"))
from projection import attributes, GATE, TYPE, WORD, require

TAG = re.compile(r"^(scalar|pointer|copy_value)!\((\w+)\);$", re.M)
FIELD = re.compile(r"^    pub (\w+): [ui](?:8|16|32|64|size),$", re.M)
PTR = "*mut core::ffi::c_void"


def sentinel(expr, ty):
    """Only these formulae are in the canonical handle catalogue."""
    terms = {
        "self.0.is_null_logic()": "v.0.is_null()",
        "self.0.addr_logic() == usize::MAX": "v.0.addr() == usize::MAX",
    } if ty == PTR else {
        "self.0@ == 0": "v.0 == 0",
        "self.0@ == -1": "v.0 == -1",
        f"self.0 == {ty}::MAX": f"v.0 == {ty}::MAX",
    }
    return " || ".join(terms[s] for s in expr.split(" || "))


def check_templates(source):
    for name, constraint in [
        ("scalar", "result.0@ == 0"), ("pointer", "result.0.is_null_logic()"),
        ("copy_value", "result == *self"),
    ]:
        block = source.split(f"macro_rules! {name} {{", 1)[1].split("\n}", 1)[0]
        require(re.findall(r"#\[ensures\((.*?)\)\]", block) == [constraint] and "#[requires" not in block,
                f"review native lowering for {name}")
        require(name == "copy_value" or "copy_value!($name);" in block, f"missing clone for {name}")


def record_fields(source, m, attrs, defaults):
    # No bitwise comparisons of padding and no made-up COM or union values.
    if m[1] != "struct" or m[3] != " {" or "PartialEq" not in attrs or "Copy" not in attrs:
        return None
    if "Default" not in attrs and m[2] not in defaults:
        return None
    body = source[m.end():source.index("\n}", m.end())]
    field = FIELD.search(body)
    return ", " + field[1] if field and "#[cfg" not in body else ""


def inventory():
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, _ = audit["packages"]()
    folder = Path(package["manifest_path"]).parent / "src/Windows"
    handles = json.loads((ROOT / "metadata/handles.json").read_text())
    runpy.run_path(str(ROOT / "scripts/check-handles.py"))["check_files"](handles, False)
    remaining = {t["path"]: t for t in handles["types"]}
    check_templates((OUT / "mod.rs").read_text())
    groups, sizes = {}, {}
    with (ROOT / "metadata/windows-inventory.csv").open() as f:
        for row in csv.DictReader(f):
            ns, gate = row["namespace"], row["feature"]
            mod = folder.joinpath(*ns.split("::")[1:], "mod.rs")
            sizes[gate] = mod.stat().st_size
            generated = OUT / "generated" / (gate + ".rs")
            if not generated.exists():
                continue
            tags = {name: tag for tag, name in TAG.findall(generated.read_text())}
            if not tags:
                continue
            source = mod.read_text(encoding="utf-8")
            defaults = set(re.findall(r"^impl Default for (\w+) \{", source, re.M))
            cases, deps = {}, {gate}
            for m in TYPE.finditer(source):
                name = m[2]
                tag = tags.get(name)
                if not tag:
                    continue
                attrs = attributes(source, m.start())
                if "target_arch" in attrs and '"x86_64"' not in attrs:
                    continue
                api = f"{ns}::{name}"
                checks = {api + "::clone": 18}
                if tag == "copy_value":
                    extra = record_fields(source, m, attrs, defaults)
                    if extra is None:
                        continue
                    checks[api + "::clone"] = 2 if extra else 1
                    test = f'record!("{api}", {api}{extra});'
                else:
                    ty = m[3][5:-2]
                    require((tag == "scalar" and WORD.fullmatch(ty)) or (tag == "pointer" and ty == PTR), api)
                    zero = "core::ptr::null_mut()" if ty == PTR else "0"
                    convert = f"|bits: u64| bits as {ty}"
                    checks[api + "::default"] = 1
                    if api in remaining:
                        item = remaining.pop(api)
                        require(item["repr"] == ty, api)
                        convert += f', |v: {api}| ' + sentinel(item["ensures"], ty)
                        checks[api + "::is_invalid"] = 18
                    test = f'word!("{api}", {api}, {zero}, {convert});'
                deps.update(GATE.findall(attrs))
                require(api not in cases, f"duplicate x64 type {api}")
                cases[api] = (test, checks)
            if cases:
                # Some projected fields refer to numerics without a local feature guard.
                if row["family"] == "WinRT":
                    deps.add("Foundation_Numerics")
                if gate == "Win32_System_WinRT_Graphics_Direct2D":
                    deps.add("Foundation")
                groups[gate] = (deps, list(cases.values()))
    require(not remaining, f"unclaimed sentinel methods: {list(remaining)[:3]}")
    return batches(groups, sizes, package["features"])


def batches(groups, sizes, features):
    packed = []
    for gate, (deps, cases) in groups.items():
        closure, todo = set(), list(deps)
        while todo:
            dep = todo.pop()
            if dep not in closure:
                closure.add(dep)
                todo.extend(features[dep])
        for batch in packed:
            if len(batch[2]) + len(cases) <= 1350 and sum(sizes[f] for f in batch[1] | closure) <= 7_000_000:
                break
        else:
            batch = (set(), set(), [])
            packed.append(batch)
        batch[0].update(deps)
        batch[1].update(closure)
        batch[2].extend(cases)
    return packed


def batch_source(cases):
    prefix = (HERE / "probe.rs").read_text().split("fn main()", 1)[0]
    calls, code = [], []
    for i in range(0, len(cases), 24):
        name = f"probe_{i}"
        calls.append(name + "();")
        code.append(f"#[inline(never)] fn {name}() {{" + "\n".join(x[0] for x in cases[i:i + 24]) + "\n}")
    return ("#![allow(unused_mut)]\n" + prefix + "\n".join(code) +
            "\nfn main(){std::thread::Builder::new().stack_size(64*1024*1024).spawn(||{\n" +
            "\n".join(calls) + "\n}).unwrap().join().unwrap();}\n")


def execute(index, group, native):
    features, _, cases = group
    target = ROOT / "target/binding-values"
    target.mkdir(exist_ok=True, parents=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    with tempfile.TemporaryDirectory(dir=target, prefix=f"batch{index}-") as tmp:
        path = Path(tmp)
        for file in ("Cargo.lock", "Cargo.toml"):
            (path / file).write_bytes((HERE / file).read_bytes())
        (path / "probe.rs").write_text(batch_source(cases), encoding="utf-8")
        cmd = ["cargo", "run" if native else "check", "--locked", "--quiet",
               "--features", ",".join("windows/" + f for f in sorted(features))]
        if not native:
            cmd.extend(["--target", "x86_64-pc-windows-gnu"])
        result = subprocess.run(cmd, check=True, env=env, cwd=path, text=True, stdout=subprocess.PIPE)
    if not native:
        return []
    expected = {key: n for _, budget in cases for key, n in budget.items()}
    rows = []
    for line in result.stdout.splitlines():
        key, count = line.split()
        require(key in expected and int(count) == expected[key], f"unexpected value probe {line}")
        rows.append({"id": key, "calls": int(count), "kind": "contract"})
        del expected[key]
    require(not expected, f"missing probes {sorted(expected)[:3]}")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--cross", action="store_true")
    parser.add_argument("--shard", help="one-based index/count, e.g. 1/4")
    parser.add_argument("--batch", type=int, action="append")
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    groups = inventory()
    if args.shard:
        part, count = map(int, args.shard.split("/"))
        require(1 <= part <= count <= len(groups) and not args.batch, "invalid type shard")
        groups = groups[part - 1::count]
    ids = [key for _, _, cases in groups for _, keys in cases for key in keys]
    require(len(ids) == len(set(ids)) and ids, "invalid type inventory")
    print(f"{len(ids)} binding operations in {len(groups)} batches", flush=True)
    if args.plan:
        exact = {key: n for _, _, cases in groups for _, budget in cases for key, n in budget.items()}
        args.plan.write_text(json.dumps({"schema": 1, "ids": sorted(ids), "exact": exact}))
    if args.native:
        require(sys.platform == "win32" and platform.machine().lower() in {"amd64", "x86_64"}
                and sys.maxsize == (1 << 63) - 1 and not args.batch
                and not args.cross and args.output, "native requires x64 Windows and a complete run")
    if args.native or args.cross:
        rows = []
        for i, group in enumerate(groups):
            if args.batch and i not in args.batch:
                continue
            print(f"binding batch {i} ({len(group[2])} types)", flush=True)
            rows.extend(execute(i, group, args.native))
        if args.native:
            args.output.write_text(json.dumps({"schema": 1, "observations": rows}))


if __name__ == "__main__":
    main()
