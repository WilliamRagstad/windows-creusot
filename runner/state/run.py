"""Plan or run private, owned-resource state transitions."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def plan():
    src = (HERE / "src/main.rs").read_text()
    src = src.replace("observe!(c, $id,", "observe_inner!(c, $id,")
    keys = re.findall(r'(?:observe|release)!\(\s*c,\s*"([^"]+)"', src)
    if not keys or len(keys) != len(re.findall(r'(?:observe|release)!\(\s*c,', src)):
        raise ValueError("unaccounted state transition")
    keys.extend(re.findall(r'narrow!\(\s*"([^"]+)"', src))
    return {"schema": 1, "ids": sorted({"windows::" + key for key in keys})}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    expected = plan()
    if args.plan:
        args.plan.write_text(json.dumps(expected))
    if args.native:
        if sys.platform != "win32" or not args.output:
            parser.error("--native needs Windows and --output")
        args.output.unlink(missing_ok=True)
        raw = subprocess.check_output(["cargo", "run", "--locked", "--quiet"], cwd=HERE)
        report = json.loads(raw)
        if sorted(row["id"] for row in report["observations"]) != expected["ids"]:
            raise ValueError("unexpected state coverage")
        args.output.write_bytes(raw)


if __name__ == "__main__":
    main()
