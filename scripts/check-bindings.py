#!/usr/bin/env python3
"""Compare wincheck signatures to the exact Windows crate in Cargo.lock."""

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


def vcs_info(package):
    metadata = Path(package["manifest_path"]).parent / ".cargo_vcs_info.json"
    return json.loads(metadata.read_text(encoding="utf-8"))


# Only the subset accepted by wincheck has this simple signature shape. Read
# its generated syn signatures, never try to split Rust source files by backend.
SPEC = re.compile(r"unsafe fn (\w+)\s*\(([^()]*)\)\s*->\s*([^;]+)")
BINDING = re.compile(r"^pub unsafe fn (\w+)\(([^()\n]*)\) -> ([^\n{]+) \{$", re.M)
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


def wincheck(apis, classifications):
    """Select the actual executable clauses by qualified ID, even in mixed files."""
    decisions = {row["id"]: row for row in classifications}
    require(len(decisions) == len(classifications) == len(apis)
            and decisions.keys() == {api["id"] for api in apis},
            "contract and testability inventories differ or contain duplicates")
    selected = {}
    for api in apis:
        key = api["id"]
        decision = decisions[key]
        if decision["backend"] != "wincheck":
            continue
        indexes = decision["checked_ensures"]
        all_indexes = list(range(1, len(api["ensures"]) + 1))
        require(indexes and all(type(i) is int and 1 <= i <= len(all_indexes) for i in indexes)
                and indexes == sorted(set(indexes))
                and decision["status"] == ("executable" if indexes == all_indexes else "partial"),
                f"{key}: inconsistent wincheck postcondition selection")
        selected[key] = {**api, "ensures": [api["ensures"][i - 1] for i in indexes]}
    require(selected, "empty wincheck catalog")
    return selected


def records(package, selected):
    root = Path(package["manifest_path"]).parent
    vcs = vcs_info(package)
    revision = vcs["git"]["sha1"]
    url = f"https://github.com/microsoft/windows-rs/blob/{revision}/{vcs['path_in_vcs']}"
    entries = []
    for api, row in sorted(selected.items()):
        namespace = api.split("::")
        name = namespace.pop()
        require(namespace[:2] == ["windows", "Win32"] and all(n.isidentifier() for n in namespace),
                f"{api}: invalid Win32 path")
        decl = SPEC.fullmatch(row["signature"])
        require(decl and decl[1] == name, f"{api}: missing or unsupported signature")
        module = root.joinpath("src/Windows", *namespace[1:], "mod.rs")
        funcs, newlines = upstream(module)
        matches = funcs.get(name, [])
        require(len(matches) == 1, f"{api}: missing, ambiguous or unsupported binding")
        original = matches[0]
        expected, actual = signature(original), signature(decl)
        require(tokens(expected) == tokens(actual),
                f"{api}: signature mismatch\nbinding: {expected}\ncontract: {actual}")
        line = bisect_right(newlines, original.start()) + 1
        entries.append({
            "id": api,
            "feature": row["feature"],
            "binding_feature": "_".join(namespace[1:]),
            "signature": expected,
            "contract": row["contract"],
            "source": f"{url}/{module.relative_to(root).as_posix()}#L{line}",
        })
    return {"package": "windows", "version": package["version"], "revision": revision,
            "apis": entries}


def checked_clauses(selected, report):
    clauses = {r["api"]: {k: r[k] for k in ("requires", "ensures")}
               for r in report["contracts"]}
    require(clauses.keys() == selected.keys() and len(clauses) == len(report["contracts"]),
            "dry run and declared functions differ")
    for api, groups in clauses.items():
        for key, actual in groups.items():
            # Reprinting a Pearlite term can separate punctuation, e.g. @. or ==>.
            require(list(map(tokens, actual)) == list(map(tokens, selected[api][key])),
                    f"{api}: generated {key} differ from selected clauses")
    return clauses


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
    package, _ = packages()
    catalog = json.loads((ROOT / "metadata/contracts.json").read_text(encoding="utf-8"))
    decisions = json.loads((ROOT / "metadata/testability.json").read_text(encoding="utf-8"))
    selected = wincheck(catalog["apis"], decisions["contracts"])
    data = records(package, selected)
    require(all(catalog[k] == data[k] for k in ("package", "version", "revision")),
            "catalog and resolved windows package differ")
    if args.runner:
        ids = cargo("run", "-q", "-p", "windows-creusot-test", "--", "--list").splitlines()
        require(sorted(ids) == [r["id"] for r in data["apis"]],
                "generated runner and contract inventory differ")
        # This is a review snapshot of the compiler output. Never use it to
        # generate tests or infer additional properties about the bindings.
        report = json.loads(cargo("run", "-q", "-p", "windows-creusot-test", "--",
                                  "--dry-run", "--cases", "1", "--seed", "42"))
        clauses = checked_clauses(selected, report)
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
