"""Cross-reference pinned native declarations and scalar Automation samples.

Only source locations and annotation names are collected here. The reviewed
parameter-level extractor and the contract compiler are independent of this index.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
META = ROOT / "metadata"
TABLE = META / "native-evidence.csv"
PINS = META / "evidence-sources.json"
VARTYPE = "modules/rostests/winetests/oleaut32/vartype.c"
# Its test body calls the *signed* conversion despite the name on the block.
MISNAMED = {"VarBoolFromUI4"}
FIELDS = ["api", "header", "first", "last", "alias_line", "sal_tokens",
          "reactos_first", "reactos_last", "review"]
# Restrict extraction to the reviewed declaration layouts. Ignore comments,
# macros, inline return calls, and all statements in Winsock wrapper functions.
START = re.compile(
    r"^(?:_Check_return_\s+)?(?:WINOLEAUTAPI |WINOLEAPI +|BOOLAPI |WINAPI |"
    r'GpStatus WINGDIPAPI |extern "C" Status WINAPI |'
    r"U_CAPI int32_t U_EXPORT2 |WINGDIAPI +(?:int|UINT|HGLRC|_Success_\(return != NULL\) HBITMAP) +WINAPI +|"
    r"WINCOMMCTRLAPI (?:HWND|HBITMAP) WINAPI |HPROPSHEETPAGE ACLUIAPI |CLFSUSER_API HANDLE WINAPI |"
    r"(?:STDAPI_\(FILETIME\)|URLCACHEAPI_\(HANDLE\)|WINOLEAPI_\(HGLOBAL\))\s+|int PASCAL FAR )?"
    r"(\w+)\s*\("
)
TOKEN = re.compile(r"\b_(?:In|Out|Inout|Outptr|When|Success|Post|Pre|Ret|Check|Reserved|"
                   r"Frees|IRQL|NETIOAPI|String|Field|Deref|Null|Maybenull|Notnull|At|Always|On_failure|Must_inspect)"
                   r"\w*?_\b")
ALIASES = re.compile(r"^#define\s+(Get\w+)\s+(K32Get\w+)\s*$")


WINSNMP = re.compile(r"^(?:HSNMP_\w+|SNMPAPI_STATUS)\s+SNMPAPI_CALL\s+(Snmp\w+)\s*$")


def declarations(header, lines, names):
    for i, line in enumerate(lines):
        if line == "WinHttpTimeFromSystemTime":
            line += lines[i + 1]
        m = START.match(line.strip())
        if header == "um/WinSnmp.h" and i + 1 < len(lines) and lines[i + 1].lstrip().startswith("("):
            m = m or WINSNMP.fullmatch(line.strip())
        if not m or m[1] not in names:
            continue
        name = m[1]
        if header == "um/winsock.h" and name != "WSARecvEx":
            continue
        if header == "um/WS2tcpip.h" and name in ("getsockopt", "setsockopt"):
            continue
        # The inline app-partition wrappers have a body rather than a prototype.
        j = i
        while j < len(lines) and not re.search(r"[;{}]", lines[j]):
            j += 1
        if j >= len(lines) or ";" not in lines[j] or j - i > 36:
            continue
        start = i
        while start and i - start < 10:
            prev = lines[start - 1].strip()
            if not prev or prev.startswith(("#", "/", "*")) or re.search(r"[;{}]", prev):
                break
            start -= 1
        block = "\n".join(lines[start:j + 1])
        tags = " ".join(sorted(set(TOKEN.findall(block))))
        yield name, (header, start + 1, j + 1, tags)


def automation_cases(lines, names):
    cases = {}
    for i, line in enumerate(lines):
        match = re.fullmatch(r"static void test_(Var\w+)\(void\)", line)
        if not match or match[1] not in names:
            continue
        name = match[1]
        j = lines.index("}", i + 1)
        # Some upstream test functions also exercise a different conversion.
        # Index only blocks with at least one conversion of the actual subject.
        if not any(re.search(rf"\(\s*{name}\s*,", s) for s in lines[i + 1:j]):
            raise ValueError(f"{name}: no direct conversion case")
        if name in cases:
            raise ValueError(f"duplicate test for {name}")
        cases[name] = (i + 1, j + 1)
    if set(cases) != names:
        raise ValueError(f"unmatched Automation tests: {names - cases.keys()}")
    return cases


def render(pins, apis, sdk, reactos):
    def read(path, root):
        data = (root / path).read_bytes().replace(b"\r\n", b"\n")
        if hashlib.sha256(data).hexdigest() != pins["sha256"][path]:
            raise ValueError(f"unreviewed revision of {path}")
        return data.decode().splitlines()

    names = {a["id"].split("::")[-1] for a in apis}
    if len(names) != len(apis):
        raise ValueError("ambiguous C name, review namespace mapping")
    hits, aliases = {}, {}
    for header in sorted(pins["sha256"]):
        if not header.endswith(".h"):
            continue
        lines = read(header, sdk)
        for name, location in declarations(header, lines, names):
            # Some headers declare both legacy and modern signatures.
            # Report the first prototype in path and line order.
            hits.setdefault(name, location)
        if header == "um/Psapi.h":
            for i, line in enumerate(lines, 1):
                m = ALIASES.fullmatch(line)
                if m:
                    aliases[m[2]] = (m[1], i)
    ole = {name for name in names if name.startswith("Var") and "From" in name}
    cases = automation_cases(read(VARTYPE, reactos), ole - MISNAMED)
    detailed = {r["api"] for r in json.loads((META / "sal.json").read_text())["records"]}
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(FIELDS)
    for api in apis:
        name = api["id"].split("::")[-1]
        native, alias = aliases.get(name, (name, ""))
        header, start, end, tags = hits[native]
        if name in ole and "_Out_" not in tags.split():
            raise ValueError(f"{name}: missing Automation output annotation")
        writer.writerow([api["id"], header, start, end, alias, tags,
                         *cases.get(name, ("", "")), "parameters" if name in detailed else "location"])
    return out.getvalue()


def validate(rows, apis, pins):
    if [r["api"] for r in rows] != [a["id"] for a in apis]:
        raise ValueError("native evidence does not cover the current Win32 catalog in order")
    detailed = {r["api"] for r in json.loads((META / "sal.json").read_text())["records"]}
    for row in rows:
        name = row["api"].split("::")[-1]
        if (row["header"] not in pins["sha256"] or not row["header"].endswith(".h")
                or not 1 <= int(row["first"]) <= int(row["last"])
                or bool(row["alias_line"]) != name.startswith("K32")
                or row["review"] != ("parameters" if name in detailed else "location")):
            raise ValueError(f"{name}: invalid SDK reference")
        if "::System::Ole::Var" in row["api"] and "From" in name and name not in MISNAMED:
            if not (1 <= int(row["reactos_first"]) < int(row["reactos_last"])
                    and "_Out_" in row["sal_tokens"].split()):
                raise ValueError(f"{name}: missing scalar sample or output annotation")
        elif row["reactos_first"] or row["reactos_last"]:
            raise ValueError(f"{name}: unexpected Automation sample")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, help="RecompiledIdlHeaders directory")
    parser.add_argument("--reactos", type=Path, help="ReactOS repository root")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if bool(args.sdk) != bool(args.reactos) or (args.write and not args.sdk):
        parser.error("regeneration requires both --sdk and --reactos")
    pins = json.loads(PINS.read_text())
    apis = [a for a in json.loads((META / "contracts.json").read_text())["apis"]
            if a["id"].startswith("windows::Win32::")]
    if args.sdk:
        data = render(pins, apis, args.sdk, args.reactos)
        if args.write:
            TABLE.write_bytes(data.encode())
        elif data != TABLE.read_text():
            raise ValueError("native evidence drift")
    rows = list(csv.DictReader(TABLE.read_text().splitlines()))
    validate(rows, apis, pins)
    print(f"{len(rows)} Win32 functions, {len({r['header'] for r in rows})} headers, "
          f"{sum(bool(r['sal_tokens']) for r in rows)} with SAL tokens, "
          f"{sum(bool(r['reactos_first']) for r in rows)} scalar sample blocks")


if __name__ == "__main__":
    main()
