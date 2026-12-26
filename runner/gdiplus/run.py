#!/usr/bin/env python3
"""Build a contract-derived GDI+ probe. Only --native actually calls Windows."""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from families import families

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PREFIX = "windows::Win32::Graphics::GdiPlus::"
MODEL = "crate::models::gdiplus::"
STATUS = MODEL + "status(result)"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def declarations():
    # Keep the source clauses, including pointer names and implicit result.
    # Check every one against the independent, tokenized free-function ledger.
    apis = {a["id"]: a for a in json.loads((ROOT / "metadata/contracts.json").read_text(encoding="utf-8"))["apis"]
            if a["id"].startswith(PREFIX)}
    compact = lambda s: "".join(s.split())
    result = {}
    for file in sorted((ROOT / "specs/src/windows/Win32/Graphics/GdiPlus").glob("flat_*.rs")):
        for block in file.read_text(encoding="utf-8").split("\n\n"):
            [sig] = re.findall(r"unsafe fn ([^\n]+?\(\n.*?\) -> gp::Status|GdipEmfToWmfBits\(\n.*?\) -> u32);", block, re.S)
            name = re.match(r"\w+", sig)[0]
            meta = apis[PREFIX + name]
            require(name not in result, "duplicate declaration " + name)
            attrs = {}
            for kind in ("requires", "ensures"):
                clauses = re.findall(r"#\[" + kind + r"\((.*?)\)\]", block)
                require(list(map(compact, meta[kind])) == list(map(compact, clauses)), name + " " + kind)
                attrs[kind] = clauses
            result[name] = (sig, attrs)
    require(len(apis) == len(result) == 624, "GDI+ ledger drift")
    return result


def scalar(term):
    """Emit the checked numeric subset. Lift operands before arithmetic."""
    term = term.replace(".is_null_logic()", ".is_null()")
    term = term.replace(".addr_logic()", ".addr()")
    term = re.sub(r"\(\*(\w+)\)@\.len\(\)", r"(\1.len() as i128)", term)
    term = re.sub(r"((?:r#)?\w+(?:::\w+|\.0|\.addr\(\))?)@", r"(\1 as i128)", term)
    require(not any(t in term for t in ("@", "==>", "^", "forall", "exists", "dead")), term)
    return term


def emit(term):
    if term == "exists<i: Int> 0 <= i && i < 32 && (^name)@[i]@ == 0":
        return "name.contains(&0)"
    if match := re.fullmatch(r"\(\^(\w+)\)@\.len\(\) == \(\*\1\)@\.len\(\)", term):
        return f"{match[1]}.len() == old_length"
    if "==>" in term:
        a, b = term.split("==>", 1)
        return f"!({emit(a.strip())}) || ({emit(b.strip())})"
    term = term.replace(MODEL, "logic::")
    return scalar(term)


def models():
    source = (ROOT / "specs/src/models/gdiplus.rs").read_text(encoding="utf-8")
    out = ["#[allow(unused_parens)] mod logic { use super::gp;"]
    for name in ("status", "buffer", "string_format", "codec_table", "pixel_format", "lock_mode", "scanlines"):
        raw = source.split(f"pub fn {name}(", 1)[1].split("\n}", 1)[0]
        params, body = raw.split(") -> bool {", 1)
        body = " ".join(body.split("pearlite! {", 1)[1].rsplit("}", 1)[0].split())
        if name == "scanlines":
            # Iterate the exact finite domain of the scan-line quantifier.
            # Both offsets and row lengths use mathematical (widened) operands.
            prefix, marker, tail = body.partition("(forall<row: Int> 0 <= row && row < height@ ==>")
            require(marker and tail.endswith(") ), }"), "review scanlines")
            body = prefix + "(0..(height as i128)).all(|row| " + tail
        params = params.replace(": Int", ": i128")
        out.append(f"pub fn {name}({params}) -> bool {{ {scalar(body)} }}")
    return "\n".join(out) + "\n}"


def wrapper(name, sig, clauses):
    require(sig.endswith(" -> gp::Status") and clauses["ensures"][0] == STATUS, name)
    signature = sig.replace("(\n", "(&mut self,\n", 1)
    args = re.findall(r"^\s*((?:r#)?\w+): ", sig, re.M)
    pre, post = clauses["requires"], clauses["ensures"]
    lines = [f"unsafe fn {signature} {{"]
    for index, term in enumerate(pre):
        lines.append(f'assert!({emit(term)}, "{name} precondition {index}");')
    for term in post:
        if found := re.match(r"\(\^(\w+)\)@\.len", term):
            lines.append(f"let old_length = {found[1]}.len();")
    lines.append(f'let result = unsafe {{ gp::{name}({", ".join(args)}) }};')
    lines.append("let valid = |result: gp::Status| " + " && ".join(f"({emit(t)})" for t in post) + ";")
    lines += [f'assert!(valid(result), "{name} rejected actual status {{}}", result.0);',
              f'assert!(!valid(gp::Status(22)) && !valid(gp::Status(-1)), "{name} accepted invalid status");',
              f'println!("{name} {{}}", result.0);', "result", "}"]
    return "\n".join(lines)


def generate():
    templates = (HERE / "src/fixtures.rs.in").read_text(encoding="utf-8")
    for key, code in families().items():
        marker = "// @" + key
        require(templates.count(marker) == 1, marker)
        templates = templates.replace(marker, code)
    require("// @" not in templates, "unexpanded fixture family")
    specs = declarations()
    names = {"GdiplusStartup"}
    # Calls are either explicit run methods or macro invocations with the
    # binding name as first argument. Verify this plan against native events.
    names.update(re.findall(r"(?:run\.|(?:must|take|probe)!\()([A-Za-z0-9_]+)", templates))
    excluded = json.loads((HERE / "unsupported.json").read_text(encoding="utf-8"))
    skipped = [op for reason, ops in excluded.items() if reason.strip() for op in ops]
    require(len(skipped) == len(set(skipped)), "duplicate unsupported API")
    require(set(specs) - names == set(skipped), "review unsupported GDI+ functions")
    generated = [models(), "#[allow(unused_parens)] impl Runner {"]
    for name in sorted(names):
        generated.append(wrapper(name, *specs[name]))
    generated.extend(["}", templates])
    return names, "\n".join(generated)


def observe(names, output):
    counts, successes = Counter(), Counter()
    for line in output.splitlines():
        name, result = line.split()
        require(name in names, f"unplanned event {name}")
        status = int(result)
        require(0 <= status <= 21, f"out-of-domain event {line}")
        counts[name] += 1
        successes[name] += status == 0
    require(names == set(counts), "unexercised: " + str(sorted(names - counts.keys())))
    return [{"id": PREFIX + n, "kind": "contract", "calls": counts[n], "successes": successes[n]}
            for n in sorted(names)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--cross", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.native and (sys.platform != "win32" or not args.output):
        parser.error("--native needs Windows and --output PATH")
    if args.output and not args.native:
        parser.error("--output requires --native")
    if args.native:
        args.output.unlink(missing_ok=True)
    names, source = generate()
    print(f"GDI+ fixtures plan {len(names)} of 624 declarations", flush=True)
    if args.plan:
        args.plan.write_text(json.dumps({"schema": 1, "ids": [PREFIX + x for x in sorted(names)]}), encoding="utf-8")
    if args.check:
        import unittest
        suite = unittest.defaultTestLoader.discover(str(HERE), pattern="test_native.py")
        require(suite.countTestCases() > 0, "missing GDI+ tests")
        if not unittest.TextTestRunner().run(suite).wasSuccessful():
            raise SystemExit(1)
    if args.cross or args.native:
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "checked.rs"
            path.write_text(source, encoding="utf-8")
            env = dict(os.environ, GDIP_CHECKS=str(path))
            if args.cross:
                subprocess.run(["cargo", "check", "--locked", "--target", "x86_64-pc-windows-gnu"],
                               cwd=HERE, env=env, check=True)
            if args.native:
                done = subprocess.run(["cargo", "run", "--quiet", "--locked", "--", work], cwd=HERE, env=env,
                                      check=True, text=True, stdout=subprocess.PIPE, timeout=600)
                events = observe(names, done.stdout)
                print(f"GDI+ observed {sum(e['calls'] for e in events)} native calls")
                args.output.write_text(json.dumps({"schema": 1, "observations": events}), encoding="utf-8")


if __name__ == "__main__":
    main()
