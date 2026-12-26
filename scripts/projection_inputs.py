"""Conservative x64 call domains for unwrapped windows-rs imports.

Only a unique WinMD row with a matching linked DLL, entry point and every
native parameter name in order can contribute facts. Never dereference a raw
pointer or assume allocated storage, ownership, initialization or OS success.
"""
from collections import defaultdict
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r'windows_core::link!\("([^"]+)" "\w+" fn (\w+)\(([^\n]*?)\)(?: -> [^;]*)?\);')
WIDTH = {f"{sign}{width}": width // 8 for width in (8, 16, 32, 64) for sign in "iu"}
WIDTH.update({"f32": 4, "f64": 8, "usize": 8, "isize": 8, "core::ffi::c_void": 1})


def native_rows():
    raw = json.loads(subprocess.check_output(
        ["cargo", "run", "--quiet", "--offline", "--locked", "--manifest-path",
         "tools/winmd/Cargo.toml", "--bin", "obligations"], cwd=ROOT))
    if (raw["schema"], raw["architecture"], raw["revision"]) != (
            1, "x64", "ac9f713f12ba61f08ad93636c7b5d602988b8320"):
        raise ValueError("review native parameter data")
    return index(raw["apis"])


def index(rows):
    grouped = defaultdict(list)
    for row in rows:
        if row["dll"] and row["entry"]:
            grouped[(row["dll"].lower(), row["entry"])].append(row["parameters"])
    return {key: items[0] for key, items in grouped.items() if len(items) == 1}


def args(text):
    """Split simple generated parameter lists, rejecting ambiguous projections."""
    if not text:
        return []
    parts = []
    for param in text.strip().rstrip(",").split(","):
        m = re.fullmatch(r"\s*(?:mut )?((?:r#)?\w+)\s*:\s*(.+)", param)
        if not m:
            return []
        parts.append((m[1], m[2]))
    return parts


def clauses(native, signature, body):
    link = LINK.search(body)
    if not link or body.count("windows_core::link!") != 1:
        return []
    dll, entry, arguments = link.groups()
    params = native.get((dll.lower(), entry))
    abi = args(arguments)
    if not params or len(params) != len(abi):
        return []
    for i, (p, (name, _)) in enumerate(zip(params, abi)):
        if p["index"] != i or not p["name"] or p["name"].lower() != name.removeprefix("r#"):
            return []
    public = dict(args(signature.partition("(")[2].partition(")")[0]))
    result = []
    for i, (p, (name, abi_ty)) in enumerate(zip(params, abi)):
        ty = public.get(name)
        if not ty or name == "result":
            continue
        if p["reserved"]:
            if ty.startswith("Option<*"):
                result.append(f"{name} == None")
            elif ty.startswith("*"):
                result.append(f"{name}.is_null_logic()")
            elif ty in WIDTH and ty[0] in "iu":
                result.append(f"{name}@ == 0")
            continue
        bound = p["buffer"]
        if bound and "index" in bound:
            other = bound["index"]
            if not (0 <= other < len(abi)) or bound["count"] != params[other]["name"]:
                raise ValueError(f"{entry}.{name}: stale count")
            count, integer = abi[other]
            if integer in WIDTH and WIDTH[integer] < 8 and integer[0] in "iu" and count not in public:
                # The count has disappeared from the public signature.
                # Require the exact fallible conversion at the projection site.
                if ty.startswith("&") and "[" in ty and f"{name}.len().try_into().unwrap()" in body:
                    result.append(f"(*{name})@.len() <= {integer}::MAX@")
                if (ty.startswith("Option<&") and "[" in ty and
                        f"{name}.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())" in body):
                    result.append(f"match {name} {{ Some(s) => (*s)@.len() <= {integer}::MAX@, None => true }}")
        pointer = re.fullmatch(r"\*(?:mut|const) (.+)", ty)
        if not pointer or not abi_ty.startswith("*") or not p["required_pointer"]:
            continue
        pointee = pointer[1]
        if not bound:
            # Opaque context pointers are often nullable without OptionalAttribute.
            if pointee != "core::ffi::c_void":
                result.append(f"!{name}.is_null_logic()")
            continue
        size = 1 if bound["units"] == "bytes" else WIDTH.get(pointee)
        if size is None:
            continue
        if "constant" in bound:
            if bound["constant"] <= 0:
                continue
            n = str(bound["constant"])
        else:
            count, integer = abi[bound["index"]]
            if integer not in WIDTH or not integer.startswith("u") or public.get(count) != integer:
                continue
            n = f"{count}@"
        result.append(f"{n} > 0 ==> (!{name}.is_null_logic() && {name}.addr_logic()@ + {n} * {size} <= usize::MAX@ + 1)")
    return result


def vtables(source):
    """Match only a directly named, non-generic vtable and its actual ABI slot."""
    tables = {}
    for table in re.finditer(r"^pub struct (\w+)_Vtbl \{\n(.*?)^\}", source, re.M | re.S):
        for slot in re.finditer(r'^    pub ((?:r#)?\w+): unsafe extern "system" fn\(([^()\n]*)\)', table[2], re.M):
            key = table[1], slot[1]
            # Conditional overloads cannot be disambiguated solely by arity.
            tables[key] = None if key in tables else slot[2].split(", ")
    return tables


def call_arguments(tail):
    """Consume one call, keeping commas inside map_or and transmute intact."""
    start = depth = 0
    arguments = []
    for pos, ch in enumerate(tail):
        if not depth and ch in "),":
            arguments.append(tail[start:pos].strip())
            if ch == ")":
                return arguments if arguments[-1] else arguments[:-1]
            start = pos + 1
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
    return []


def slice_bounds(tables, owner, name, signature, body):
    """Match each slice conversion to its own formal parameter by position.

    This independent source check also covers driver imports without WinMD.
    No width is inferred from an API name or a neighbouring length.
    """
    if ".len().try_into().unwrap()" not in body:
        return []
    if owner:
        types = tables.get((owner, name))
        marker = f"(windows_core::Interface::vtable(self).{name})("
    else:
        link = LINK.search(body)
        if not link or link[2] != name or body.count("windows_core::link!") != 1:
            return []
        types = [ty for _, ty in args(link[3])]
        marker = name + "("
        body = body[link.end():]
    if not types or body.count(marker) != 1:
        return []
    actual = call_arguments(body.partition(marker)[2])
    if len(actual) != len(types):
        return []
    result = []
    for expression, ty in zip(actual, types):
        if ty not in {"u8", "i8", "i16", "u16", "i32", "u32"}:
            continue
        direct = re.fullmatch(r"((?:r#)?\w+)\.len\(\)\.try_into\(\)\.unwrap\(\)", expression)
        optional = re.fullmatch(r"((?:r#)?\w+)\.as_deref\(\)\.map_or\(0, \|slice\| slice\.len\(\)\.try_into\(\)\.unwrap\(\)\)", expression)
        if direct and re.search(rf"[(,] *{direct[1]}: &(?:mut )?\[", signature):
            result.append(f"(*{direct[1]})@.len() <= {ty}::MAX@")
        if optional and re.search(rf"[(,] *(?:mut )?{optional[1]}: Option<&(?:mut )?\[", signature):
            result.append(f"match {optional[1]} {{ Some(s) => (*s)@.len() <= {ty}::MAX@, None => true }}")
    return list(dict.fromkeys(result))
