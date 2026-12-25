#!/usr/bin/env python3
"""Census of the generated Rust projection in the locked windows package."""

import argparse
from collections import Counter
import csv
from io import StringIO
from pathlib import Path
import re
import runpy

ROOT = Path(__file__).resolve().parents[1]
FIELDS = (
    "free_functions", "instance_methods", "associated_functions", "result_members", "async_members",
    "classes", "static_classes", "interfaces", "delegates", "records", "unions", "wrappers",
    "enums", "flags", "is_invalid", "aliases", "reexports", "constants", "associated_constants",
)
# These patterns describe the *generated* source format, not arbitrary Rust.
FUNCTION = re.compile(r"pub (?:(?:unsafe|const) )*fn ((?:r#)?\w+)(?:<.*>)?\((.*)")
INHERENT = re.compile(r"impl(?:<.+>)? (\w+)(?:<.+>)? \{")
MODULE = re.compile(r'#\[cfg\(feature = "(\w+)"\)\]\npub mod (\w+);', re.M)
ASYNC = re.compile(r"windows_future::IAsync(?:Action|Operation)(?:WithProgress)?\b")
ASYNC_ALIAS = re.compile(r"^pub type (\w+) = " + ASYNC.pattern, re.M)
WDK_IMPORT = re.compile(r'^    windows_core::link!\("([^"]+)"')


def check(ok, message):
    if not ok:
        raise ValueError(message)


def measure(source, family):
    """Count raw declarations. Keep vtable construction and trait impls out of callable totals."""
    n = Counter()
    aliases = set(ASYNC_ALIAS.findall(source))
    flags = Counter()
    operators = Counter()
    lines = source.splitlines()
    owner = None
    imports = Counter()
    in_wdk_function = False
    for i, line in enumerate(lines):
        if in_wdk_function:
            if line == "}":
                check(len(targets) == 1, "expected one Wdk import per free function")
                imports.update(targets)
                in_wdk_function = False
            elif link := WDK_IMPORT.match(line):
                targets.append(link[1])
            continue
        if line.startswith("impl"):
            item = INHERENT.fullmatch(line)
            owner = item[1] if item and " for " not in line else None
            if line.startswith("impl core::ops::BitOr for "):
                operators[line.split()[3]] += 1
        elif line == "}":
            owner = None
        elif line.startswith("windows_core::imp::define_winrt_interface!("):
            n["interfaces"] += 1
        elif line.startswith("windows_core::imp::define_interface!("):
            n["delegates" if family == "WinRT" else "interfaces"] += 1
        elif line.startswith("pub struct "):
            if "_Vtbl" in line:
                continue
            if line.endswith(" {"):
                n["records"] += 1
            elif "(pub " in line:
                n["enums" if family == "WinRT" else "wrappers"] += 1
            elif family == "WinRT" and line.endswith("(windows_core::IUnknown);"):
                n["classes"] += 1
            elif family == "WinRT" and "(windows_core::IUnknown, core::marker::PhantomData" in line:
                n["delegates"] += 1  # Generic delegate, e.g. TypedEventHandler<TSender, TResult>.
            elif family == "WinRT" and line.endswith(";") and "(" not in line:
                n["static_classes"] += 1
            else:
                raise ValueError(f"unrecognized struct at line {i+1}: {line}")
        elif line.startswith(("pub ", "    pub ")):
            member = line.startswith("    ")
            decl = line.lstrip()
            fn = FUNCTION.match(decl)
            if fn and not member:
                n["free_functions"] += 1
                if family == "Wdk":
                    in_wdk_function = True
                    targets = []
            elif fn:
                check(owner, f"unrecognized implementation at line {i+1}: {line}")
                if owner.endswith("_Vtbl"):
                    continue
                name, args = fn.groups()
                # A long declaration can wrap immediately after the opening parenthesis.
                if not args:
                    end = next((j for j in range(i+1, len(lines)) if lines[j].startswith("    )")), None)
                    check(end is not None, f"unterminated method {name}")
                    args = " ".join(lines[i+1:end+1]).strip()
                receiver = re.match(r"(?:&(?:mut )?)?self\b", args)
                n["instance_methods" if receiver else "associated_functions"] += 1
                _, result, ty = args.partition(") -> windows_core::Result<")
                if result:
                    n["result_members"] += 1
                    if ASYNC.match(ty) or ty.partition(">")[0] in aliases:
                        n["async_members"] += 1
                if name == "contains":
                    flags[owner] += 1
                if name == "is_invalid":
                    n["is_invalid"] += 1
            elif decl.startswith("pub const "):
                n["associated_constants" if member else "constants"] += 1
            elif member:  # Fields, including function pointers.
                check(not re.match(r"pub (?:\w+ )*fn ", decl), f"unrecognized method: {line}")
            elif decl.startswith("pub type "):
                n["aliases"] += 1
            elif decl.startswith("pub use "):
                n["reexports"] += 1
            elif decl.startswith("pub union "):
                n["unions"] += 1
            else:
                check(decl.startswith(("pub mod ", "pub trait ")), f"unrecognized declaration: {line}")
    check(flags == operators, "contains and BitOr declarations disagree")
    n["flags"] = flags.total()
    if family == "WinRT":
        check(n["enums"] == source.count('from_slice(b"enum('), "enum metadata mismatch")
        check(n["classes"] == source.count("::for_class::<"), "class metadata mismatch")
        check(n["delegates"] == source.count("let com = windows_core::imp::DelegateBox"), "delegate mismatch")
    check(not in_wdk_function, "missing Wdk import or unclosed function")
    return n, imports


def census(root, features):
    rows, imports = {}, Counter()
    declared = set()
    for path in sorted(root.rglob("mod.rs")):
        source = path.read_text(encoding="utf-8")
        parts = path.parent.relative_to(root).parts
        for feature, child in MODULE.findall(source):
            expected = "_".join((*parts, child))
            check(feature == expected and feature not in declared, f"module gate drift for {expected}")
            declared.add(feature)
        if not parts:
            continue
        feature = "_".join(parts)
        check(feature in features, f"missing feature {feature}")
        if len(parts) > 1:
            check("_".join(parts[:-1]) in features[feature], f"detached feature {feature}")
        family = parts[0] if parts[0] in {"Win32", "Wdk"} else "WinRT"
        try:
            counts, links = measure(source, family)
        except ValueError as error:
            raise ValueError(f"{feature}: {error}") from error
        rows[feature] = (family, "::".join(parts), counts)
        imports.update(links)
    check(declared == set(rows) == set(features) - {"default", "docs", "std"},
          "Cargo features, module declarations and files differ")
    return rows, imports


def csv_table(rows):
    out = StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["family", "namespace", "feature", *FIELDS])
    for gate, (family, module, counts) in sorted(rows.items()):
        writer.writerow([family, "windows::" + module, gate, *(counts[k] for k in FIELDS)])
    return out.getvalue()


def summarize(rows, family, root=None):
    counts = Counter()
    for group, module, n in rows.values():
        if group == family and (not root or module.split("::")[0] == root):
            counts.update(n)
            counts["modules"] += 1
    return counts


def table(headings, rows):
    def row(cells):
        return "| " + " | ".join(f"{v:,}" if isinstance(v, int) else v for v in cells) + " |\n"
    return row(headings) + row(["---"] + ["---:"] * (len(headings)-1)) + "".join(row(r) for r in rows)


def render(version, vcs, rows, imports):
    revision = vcs["git"]["sha1"]
    base = f"https://github.com/microsoft/windows-rs/tree/{revision}/{vcs['path_in_vcs']}/src/Windows"
    winrt = summarize(rows, "WinRT")
    families = ("WinRT", "Wdk", "Win32")
    roots = sorted({m.split("::")[0] for f, m, _ in rows.values() if f == "WinRT"})
    api_keys = ("modules", "free_functions", "instance_methods", "associated_functions",
                "result_members", "async_members")
    type_keys = ("records", "unions", "wrappers", "enums", "flags", "is_invalid", "aliases",
                 "constants", "associated_constants")

    def columns(n, keys):
        return [n[k] for k in keys]

    def linked(name):
        return f"[`{name}`]({base}/{name.replace('::', '/')})"

    by_family = [(f, summarize(rows, f)) for f in families]
    calls = table(["Projection", "Modules", "Free functions", "Instance", "Associated", "Result", "Async"],
                  ([f, *columns(n, api_keys)] for f, n in by_family))
    types = table(["Projection", "Records", "Unions", "Wrappers", "Enums", "Flags", "Sentinels",
                   "Aliases", "Constants", "Associated constants"],
                  ([f, *columns(n, type_keys)] for f, n in by_family))
    domains = [(linked(root), summarize(rows, "WinRT", root)) for root in roots]
    domains.append(("**All WinRT**", winrt))
    projection = table(["Root", "Modules", "Instance", "Associated", "Async", "Classes", "Static classes",
                        "Interfaces", "Delegates", "Records", "Enums", "Flags"],
                       ([label, *columns(n, ("modules", "instance_methods", "associated_functions",
                                             "async_members", "classes", "static_classes", "interfaces",
                                             "delegates", "records", "enums", "flags"))]
                        for label, n in domains))
    driver_keys = ("free_functions", "records", "unions", "wrappers", "flags", "is_invalid")
    driver = table(["Module", "Free functions", "Records", "Unions", "Wrappers", "Flags", "Sentinels"],
                   ([linked(m), *columns(n, driver_keys)] for f, m, n in sorted(rows.values()) if f == "Wdk"))
    libraries = table(["Import name", "Wdk functions"],
                      ([f"`{name}`", count] for name, count in sorted(imports.items(), key=lambda p: (-p[1], p[0]))))
    members = winrt["instance_methods"] + winrt["associated_functions"]
    return f"""# Windows projection inventory

The [locked Rust projection]({base}) in `windows {version}` has
**{len(rows):,} feature-gated modules**. The [namespace CSV](../metadata/windows-inventory.csv)
lists every module with its exact Rust path and Cargo feature. These counts describe the
upstream API surface. The [contract ledger](coverage.md) tracks implemented specifications.

## Call shapes

{calls}
Instance and associated columns count public inherent functions with and without a
receiver, respectively. **Result** counts the subset returning a direct
`windows_core::Result<T>`. **Async** counts the subset of those results carrying
`windows_future::IAsyncAction`, `IAsyncOperation`, either progress variant or a local
alias to one of them. Neither column counts free functions.

## Data and named constants

{types}
Records include public field-bearing structs, including generated nested records.
WinRT enums are tuple structs with enum metadata. Win32 and Wdk use transparent
wrappers for several purposes, including handles and enum values. The wrappers
column keeps them together. **Flags** counts the subset with both an inherent
`contains` method and a `BitOr` implementation. **Sentinels** counts `is_invalid`
methods. Aliases count `pub type` declarations, including callback signatures.
Named constants occur both at module scope and on individual types.

## Windows Runtime by root

WinRT spans {len(roots)} roots and {members:,} inherent members.
Of these, {winrt['result_members']:,} ({winrt['result_members']/members:.1%}) return a
projected `Result`. A free-function inventory would miss all of these calls.
A class and its interfaces can expose the same operation on different Rust types.

{projection}
Classes use an `IUnknown` wrapper and class metadata. Static classes use unit structs.
Interfaces include generated activation and factory interfaces, even when their
methods are exposed through a class. Delegates include generic handlers.
The Win32 projection separately defines {summarize(rows, 'Win32')['interfaces']:,}
COM-style interfaces in this tree.

### Re-exported types

The {winrt['reexports']} WinRT re-exports in [Foundation]({base}/Foundation)
point to the `windows-time`, `windows-future`, `windows-reference`,
`windows-collections` and `windows-numerics` crates. For example, `DateTime`,
`IAsyncOperation`, `IVectorView` and `Vector3` are declared in those packages.
Their own methods lie outside this source census. The CSV counts each `pub use`
separately. The `windows::core` re-export in `src/lib.rs` is also outside this tree.

## Windows Driver Kit

{driver}
### Link targets of Wdk free functions

Each entry comes from a `windows_core::link!` declaration inside a public function.
The imported library alone does not establish whether an operation may run in a
user-mode test process. Check the execution environment, caller obligations and
lifetime rules of each binding before designing a test adapter.

{libraries}
## Scope and reproducibility

The [survey script](../scripts/survey-windows.py) reads every generated
`src/Windows/**/mod.rs` before conditional compilation, including namespace
containers with no direct items. It checks Cargo features, parent gates and module
declarations. Architecture-specific declarations can therefore appear more than
once. A module's feature may need additional dependency features to expose an item.

Counts omit ABI vtables, trait methods, private helpers, hand-written extensions,
companion-crate implementations and the root module. They measure Rust declarations,
with no guarantee of distinct native exports, OS availability or contract strength.
The scanner checks the generated format of this pinned version. Revisit the format
checks when updating the package.

Run `cargo fetch --locked` once. Then run `python3 scripts/survey-windows.py`
offline to check both files. Use `--write` to refresh them after reviewing an update.
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh Markdown and CSV inventories")
    args = parser.parse_args()
    audit = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))
    package, _ = audit["packages"]()
    root = Path(package["manifest_path"]).parent / "src/Windows"
    rows, imports = census(root, package["features"])
    outputs = {
        ROOT / "metadata/windows-inventory.csv": csv_table(rows),
        ROOT / "docs/windows-inventory.md": render(package["version"], audit["vcs_info"](package), rows, imports),
    }
    for path, content in outputs.items():
        if args.write:
            path.write_text(content, encoding="utf-8")
        elif not path.exists() or path.read_text(encoding="utf-8") != content:
            raise SystemExit(f"{path.name} drift. Review the projection before using --write")
    for family in ("WinRT", "Wdk", "Win32"):
        n = summarize(rows, family)
        print(f"{family}: {n['modules']} modules, {n['free_functions']} free functions, "
              f"{n['instance_methods']} instance methods, {n['associated_functions']} associated functions")


if __name__ == "__main__":
    main()
