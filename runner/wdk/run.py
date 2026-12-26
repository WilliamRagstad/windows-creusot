"""Plan or exercise the user-mode WDK Rtl scenarios on Windows."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile


PACKAGE = Path(__file__).resolve().parent
METADATA = PACKAGE.parents[1] / "metadata" / "contracts.json"


NAMESPACES = {
    "fs": "windows::Wdk::Storage::FileSystem::",
    "sys": "windows::Wdk::System::SystemServices::",
}


def ids():
    metadata = json.loads(METADATA.read_text(encoding="utf-8"))
    namespaces = tuple(prefix + "Rtl" for prefix in NAMESPACES.values())
    planned = sorted(api["id"] for api in metadata["apis"] if api["id"].startswith(namespaces))
    if len(planned) != 57 or len(set(planned)) != 57:
        raise ValueError("review the WDK Rtl inventory and update fixtures")
    return planned


def check(planned):
    source = "\n".join(f.read_text(encoding="utf-8") for f in (PACKAGE / "src").rglob("*.rs"))
    cases = re.findall(r"call!\(\s*\w+\s*,\s*(\w+)::(Rtl\w+)\(", source)
    observed = {NAMESPACES[namespace] + name for namespace, name in cases}
    if set(planned) != observed:
        raise ValueError(f"WDK scenario mismatch {set(planned) ^ observed}")

    # Keep every selected status translation synchronized with the capture.
    apis = json.loads(METADATA.read_text(encoding="utf-8"))["apis"]
    status = next(a for a in apis if a["id"] == NAMESPACES["fs"] + "RtlNtStatusToDosErrorNoTeb")
    clauses = {
        tuple(re.findall(r"Foundation :: (\w+)", clause)) for clause in status["ensures"]
    }
    mappings = set(re.findall(r"\(\s*(STATUS_\w+)\s*,\s*((?:NO_ERROR|ERROR_\w+))\s*,?\s*\)", source))
    if clauses != mappings or len(clauses) != len(status["ensures"]):
        raise ValueError("status mappings diverged from RtlNtStatusToDosErrorNoTeb")
    subprocess.run(["cargo", "test", "--locked"], cwd=PACKAGE, check=True)


def native(output, planned):
    output = output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.unlink(missing_ok=True)
    if sys.platform != "win32":
        raise SystemExit("Native WDK conformance requires Windows")
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        report = Path(tmp) / "wdk.json"
        subprocess.run(
            ["cargo", "run", "--release", "--locked", "--", str(report)],
            cwd=PACKAGE, check=True,
        )
        obj = json.loads(report.read_text(encoding="utf-8"))
        rows = obj["observations"]
        if obj["schema"] != 1 or sorted(row["id"] for row in rows) != planned:
            raise ValueError("incomplete or unexpected WDK observations")
        for row in rows:
            kind = "domain" if row["id"].endswith(("::RtlRandom", "::RtlRandomEx")) else "scenario"
            if row["kind"] != kind or type(row["calls"]) is not int or row["calls"] < 1:
                raise ValueError(f"invalid WDK observation {row}")
        report.replace(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true", help="check scenarios and portable models")
    action.add_argument("--plan", type=Path, help="write the intended API ids")
    action.add_argument("--native", action="store_true", help="execute on Windows")
    parser.add_argument("--output", type=Path, help="native observations JSON")
    args = parser.parse_args()
    if args.native != (args.output is not None):
        parser.error("--native and --output must be supplied together")
    planned = ids()
    if args.plan:
        args.plan.parent.mkdir(parents=True, exist_ok=True)
        args.plan.write_text(
            json.dumps({"schema": 1, "ids": planned}, indent=2) + "\n", encoding="utf-8"
        )
    elif args.check:
        check(planned)
    else:
        native(args.output, planned)


if __name__ == "__main__":
    main()
