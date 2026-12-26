"""Plan ICU conformance, test predicate evaluation or exercise Windows ICU."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile


PACKAGE = Path(__file__).resolve().parent
METADATA = PACKAGE.parents[1] / "metadata" / "contracts.json"


def ids():
    apis = json.loads(METADATA.read_text(encoding="utf-8"))["apis"]
    planned = sorted(api["id"] for api in apis if api["feature"] == "proof-win32-icu")
    if len(planned) != 93 or len(set(planned)) != 93:
        raise ValueError("review the changed ICU contract inventory and update fixtures")
    return planned


def native(output, planned):
    output = output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.unlink(missing_ok=True)
    if sys.platform != "win32":
        raise SystemExit("Native ICU conformance requires Windows")
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        report = Path(tmp) / "icu.json"
        subprocess.run(
            ["cargo", "run", "--release", "--locked", "--", str(report)],
            cwd=PACKAGE, check=True,
        )
        obj = json.loads(report.read_text(encoding="utf-8"))
        rows = obj["observations"]
        if obj["schema"] != 1 or sorted(row["id"] for row in rows) != planned:
            raise ValueError("incomplete or unexpected ICU observations")
        for row in rows:
            if row["kind"] != "contract" or type(row["calls"]) is not int or row["calls"] < 1:
                raise ValueError(f"invalid ICU observation {row}")
        report.replace(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true", help="run portable mutation tests")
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
        subprocess.run(["cargo", "test", "--locked"], cwd=PACKAGE, check=True)
    else:
        native(args.output, planned)


if __name__ == "__main__":
    main()
