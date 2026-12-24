#!/usr/bin/env python3
"""Compare reviewed declarations to the exact Windows crate in Cargo.lock."""

import argparse
from bisect import bisect_right
from collections import Counter
import difflib
from functools import lru_cache
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "metadata/bindings.json"
TARGET = "x86_64-pc-windows-gnu"


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def cargo(command, *args):
    return subprocess.check_output(
        ["cargo", command, "--locked", "--offline", *args], cwd=ROOT, text=True
    )


def packages():
    result = json.loads(cargo("metadata", "--format-version", "1", "--all-features",
                              "--filter-platform", TARGET))
    crates = result["packages"]
    specs = next(p for p in crates if p["name"] == "windows-creusot")
    bindings = [p for p in crates if p["name"] == "windows"]
    require(len(bindings) == 1, "expected exactly one resolved windows package")
    windows = bindings[0]
    require(windows["source"] == "registry+https://github.com/rust-lang/crates.io-index",
            "expected the pinned crates.io windows package")
    dependency = next(d for d in specs["dependencies"] if d["name"] == "windows")
    require(dependency["req"] == "=" + windows["version"], "pin windows to an exact version")
    return windows, specs["features"]


# This audit reads only the supported free-function declaration shape. Reject
# other forms instead of guessing at arbitrary Rust syntax or compiling a crate.
SPEC = re.compile(r"^\s*unsafe\s+fn\s+(\w+)\s*\(([^()]*)\)\s*->\s*([^;]+);", re.M)
BINDING = re.compile(r"^pub unsafe fn (\w+)\(([^()\n]*)\) -> ([^\n{]+) \{$", re.M)
HEADER = re.compile(r"win32_spec!\s*{\s*mod\s+(windows\.Win32(?:\.\w+)*)\s*{")
PARAM = re.compile(r"(?:mut\s+)?\w+\s*:\s*([^,]+)")


def signature(match):
    name, arguments, result = match.groups()
    types = []
    for argument in arguments.strip().removesuffix(",").split(",") if arguments.strip() else []:
        param = PARAM.fullmatch(argument.strip())
        require(param, f"unsupported parameter for {name}: {argument}")
        types.append(param[1].strip())
    return f"unsafe fn {name}({', '.join(types)}) -> {result.strip()}"


def tokens(text):
    return re.findall(r"\w+|[^\w\s]", text)


@lru_cache(maxsize=None)
def upstream(module):
    functions = {}
    source = module.read_text(encoding="utf-8")
    for match in BINDING.finditer(source):
        functions.setdefault(match[1], []).append(match)
    return functions, [i.start() for i in re.finditer("\n", source)]


def records(package, features):
    root = Path(package["manifest_path"]).parent
    vcs = json.loads((root / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
    revision = vcs["git"]["sha1"]
    url = f"https://github.com/microsoft/windows-rs/blob/{revision}/{vcs['path_in_vcs']}"
    entries = {}
    for path in sorted((ROOT / "specs/src/windows").rglob("*.rs")):
        relative = path.relative_to(ROOT).as_posix()
        source = re.sub(r"//[^\n]*", "", path.read_text(encoding="utf-8"))
        headers = HEADER.findall(source)
        require(len(headers) == 1, f"{relative}: expected one dotted Win32 namespace")
        namespace = headers[0].split(".")
        require(path.parent.relative_to(ROOT / "specs/src").parts == tuple(namespace),
                f"{relative}: path must match {headers[0]}")
        feature = "_".join(namespace[1:])
        domains = [d for d in features["all-contracts"]
                   if f"windows/{feature}" in features[d]]
        require(len(domains) == 1, f"{relative}: expected a single contract feature for {feature}")
        module = root.joinpath("src/Windows", *namespace[1:], "mod.rs")
        funcs, newlines = upstream(module)
        declarations = list(SPEC.finditer(source))
        require(declarations and len(declarations) == len(re.findall(r"\bfn\b", source)),
                f"{relative}: missing or unsupported function declaration")
        for decl in declarations:
            api = "::".join([*namespace, decl[1]])
            require(api not in entries, f"duplicate contract {api}")
            matches = funcs.get(decl[1], [])
            require(len(matches) == 1, f"{api}: missing, ambiguous or unsupported binding")
            original = matches[0]
            expected, actual = signature(original), signature(decl)
            require(tokens(expected) == tokens(actual),
                    f"{api}: signature mismatch\nbinding: {expected}\ncontract: {actual}")
            line = bisect_right(newlines, original.start()) + 1
            entries[api] = {
                "id": api,
                "feature": domains[0],
                "binding_feature": feature,
                "signature": expected,
                "contract": relative,
                "source": f"{url}/{module.relative_to(root).as_posix()}#L{line}",
            }
    require(entries, "empty declaration catalog")
    return {"package": "windows", "version": package["version"], "revision": revision,
            "apis": [entries[key] for key in sorted(entries)]}


def inventory(package):
    base = Path(package["manifest_path"]).parent / "src/Windows/Win32"
    items = re.compile(rb"^pub (?:unsafe )?(?:const )?(fn|struct|union|enum|type) \w+", re.M)
    counts = Counter()
    modules = list(base.rglob("mod.rs"))
    for module in modules:
        counts.update(t.decode("ascii") for t in items.findall(module.read_bytes()))
    print(f"Raw Win32 source counts before cfg filtering: {len(modules)} modules, {dict(counts)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh the review snapshot")
    parser.add_argument("--inventory", action="store_true", help="count top-level declarations")
    parser.add_argument("--runner", action="store_true", help="compare with wincheck --list")
    args = parser.parse_args()
    package, features = packages()
    data = records(package, features)
    if args.runner:
        ids = cargo("run", "-q", "-p", "windows-creusot-test", "--", "--list").splitlines()
        require(sorted(ids) == [r["id"] for r in data["apis"]],
                "generated runner and contract inventory differ")
        # This is a review snapshot of the compiler output. Never use it to
        # generate tests or infer additional properties about the bindings.
        report = json.loads(cargo("run", "-q", "-p", "windows-creusot-test", "--",
                                  "--dry-run", "--cases", "1", "--seed", "42"))
        clauses = {r["api"]: {k: r[k] for k in ("requires", "ensures")}
                   for r in report["contracts"]}
        require(sorted(clauses) == sorted(ids) and len(ids) == len(report["contracts"]),
                "dry run and declared functions differ")
        snapshot = ROOT / "metadata/clauses.json"
        rendered = json.dumps(clauses, indent=2, sort_keys=True) + "\n"
        if args.write:
            snapshot.write_text(rendered, encoding="utf-8")
        else:
            require(snapshot.read_text(encoding="utf-8") == rendered,
                    "clause drift: inspect the contracts and generated output before --write --runner")
    if args.inventory:
        inventory(package)
    snapshot = json.dumps(data, indent=2) + "\n"
    if args.write:
        SNAPSHOT.write_text(snapshot, encoding="utf-8")
    else:
        previous = SNAPSHOT.read_text(encoding="utf-8")
        if previous != snapshot:
            print("".join(difflib.unified_diff(previous.splitlines(True), snapshot.splitlines(True),
                                              fromfile="reviewed", tofile="resolved")))
            raise SystemExit("review the diff before running check-bindings.py --write")
    print(f"Matched {len(data['apis'])} declarations against windows {package['version']}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
