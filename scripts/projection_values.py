#!/usr/bin/env python3
"""Derive named numeric domains and audit each Free implementation, offline."""
from collections import defaultdict, Counter
import csv
import json
from io import StringIO
from pathlib import Path
import re
import runpy

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "specs/src/projection"
FREE = re.compile(r'^impl windows_core::Free for (\w+) \{(.*?)^\}', re.M | re.S)
CALL = re.compile(r'^\s*windows_core::link!\("([^"]+)" "[^"]+" fn (\w+)\(.*\);$', re.M)
WORD = re.compile(r'^pub struct (\w+)\(pub ([iu](?:8|16|32|64|size))\);', re.M)
CONSTANT = re.compile(r"^pub const (\w+): (\w+) = (.*);$", re.M)
ASSOCIATED = re.compile(r"^impl (\w+) \{\n(.*?)^\}", re.S | re.M)


def release(body):
    """Match the entire implementation including argument order and ignored result."""
    m = CALL.search(body)
    if not m:
        raise ValueError(f"unrecognized release import: {body[:100]}")
    for args in ("self.0", "self.0, 0"):
        expected = f"""#[inline] unsafe fn free(&mut self) {{
            if !self.is_invalid() {{ {m[0]} unsafe {{ {m[2]}({args}); }} }}
        }}"""
        if expected.split() == body.split():
            return m[1], m[2], args
    raise ValueError(f"unexpected release implementation: {body}")


def domains(source):
    """Include a local type only if every one of its local constants is understood."""
    types = dict(WORD.findall(source))
    values = defaultdict(list)
    rejected = set()
    for name, ty, literal in CONSTANT.findall(source):
        if ty not in types:
            continue
        match = re.fullmatch(re.escape(ty) + r"\((-?\d+)\)", literal)
        if match:
            values[ty].append((name, int(match[1])))
        else:
            rejected.add(ty)
    for ty, block in ASSOCIATED.findall(source):
        if ty not in types:
            continue
        matches = re.findall(r"^    pub const (\w+): Self = Self\((-?\d+)\);$", block, re.M)
        if len(matches) != block.count("pub const ") - block.count("pub const fn "):
            rejected.add(ty)
        values[ty].extend((name, int(value)) for name, value in matches)
    return {ty: rows for ty, rows in values.items() if rows and ty not in rejected}


def intervals(values):
    result = []
    for value in sorted(set(values)):
        if result and result[-1][1] == value - 1:
            result[-1] = (result[-1][0], value)
        else:
            result.append((value, value))
    return result


def expression(ranges):
    if len(ranges) == 1:
        low, high = ranges[0]
        if low == high:
            return f"v.0@ == {low}"
        return f"({low} <= v.0@ && v.0@ <= {high})"
    half = len(ranges) // 2
    return f"({expression(ranges[:half])} || {expression(ranges[half:])})"


def generate(root):
    guards = {h["path"]: h["ensures"] for h in
              json.loads((ROOT / "metadata/handles.json").read_text())["types"]}
    counts = Counter()
    table = StringIO()
    writer = csv.writer(table, lineterminator="\n")
    writer.writerow(["type", "library", "function", "arguments"])
    catalog = []
    values = StringIO()
    index = csv.writer(values, lineterminator="\n")
    index.writerow(["family", "feature", "domains", "names", "distinct", "releases"])
    with (ROOT / "metadata/windows-inventory.csv").open() as f:
        rows = list(csv.DictReader(f))
    for row in rows:
        namespace, gate = row["namespace"], row["feature"]
        path = root.joinpath(*namespace.split("::")[1:], "mod.rs")
        source = path.read_text(encoding="utf-8")
        known = domains(source)
        lines = []
        names = distinct = 0
        for ty, items in sorted(known.items()):
            numbers = {v for _, v in items}
            names += len(items)
            distinct += len(numbers)
            predicate = expression(intervals(numbers))
            if predicate.startswith("("):
                predicate = predicate[1:-1]
            lines.extend(["    #[logic(open)]", f"    pub fn named_{ty}(v: {namespace}::{ty}) -> bool {{",
                          f"        pearlite! {{ {predicate} }}", "    }"])
        if row["family"] == "WinRT":
            if len(known) != int(row["enums"]) or names != int(row["associated_constants"]):
                raise ValueError(f"{namespace}: enum or associated constant drift")
        releases = 0
        for ty, body in FREE.findall(source):
            dll, fn, args = release(body)
            writer.writerow([f"{namespace}::{ty}", dll, fn, args])
            path = f"{namespace}::{ty}"
            invalid = guards[path].replace("self.", "before.wrapper.")
            ticket = f"crate::projection::ownership::Ticket<{path}>"
            lines.extend([f"    release!({path});", "    #[logic(open)]",
                          f"    pub fn free_{ty}(before: {ticket}, after: {ticket}) -> bool {{",
                          f"        pearlite! {{ if {invalid} {{ before == after }} else {{",
                          "            crate::projection::ownership::attempt(before, after)",
                          "        } }", "    }"])
            releases += 1
        if not lines:
            continue
        index.writerow([row["family"], gate, len(known), names, distinct, releases])
        counts.update(domains=len(known), names=names, distinct=distinct, releases=releases)
        if releases:
            lines.insert(0, "    use creusot_std::std::ptr::PointerExt;")
        catalog.extend([f'#[cfg(feature = "projection-{gate}")]', f"pub mod {gate} {{",
                        "    use creusot_std::prelude::*;", *lines, "}"])
    if counts["releases"] != 128:
        raise ValueError("review changes to the Free trait family")
    return {
        OUT / "values.rs": "// Generated by scripts/projection_values.py\n" + "\n".join(catalog) + "\n",
        ROOT / "metadata/releases.csv": table.getvalue(),
        ROOT / "metadata/numeric-domains.csv": values.getvalue(),
    }, counts


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, features = audit["packages"]()
    files, counts = generate(Path(package["manifest_path"]).parent / "src/Windows")
    for gate in re.findall(r'feature = "([^"]+)"', files[OUT / "values.rs"]):
        if gate not in features:
            raise ValueError(f"missing feature {gate}")
    for path, data in files.items():
        if not path.exists() or path.read_text(encoding="utf-8") != data:
            if not args.write:
                raise SystemExit(f"{path} drift, review before regenerating with --write")
            path.write_text(data, encoding="utf-8")
    print(dict(counts))
