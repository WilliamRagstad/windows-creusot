#!/usr/bin/env python3
"""Check a full, unsharded Windows CI report against the reviewed API inventory."""

import argparse
import json
from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CASES = 10_000


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique_object)


def expect(obj, where, **fields):
    require(isinstance(obj, dict), f"{where}: expected object")
    for key, value in fields.items():
        # JSON true, 1 and 1.0 must be distinct, even though Python equates them.
        require(key in obj and type(obj[key]) is type(value) and obj[key] == value,
                f"{where}.{key}: expected {value!r}")


def signature_tokens(text):
    return re.findall(r"\w+|[^\w\s]", text)


def check_contract(run, signature):
    api = run["api"]
    expect(run, api, accepted=CASES, calls=CASES, shrink_calls=0)
    require(run.keys().isdisjoint({"original", "reduced", "replay_result"}),
            f"{api}: unexpected failure or replay data")

    # The runner emits anonymous function types with fully qualified Win32 types.
    namespace, name = api.rsplit("::", 1)
    actual = run.get("signature")
    require(isinstance(actual, str), f"{api}: missing signature")
    tokens = signature_tokens(actual)
    prefix = signature_tokens(f"::{namespace}::")
    for i in reversed(range(len(tokens))):
        if tokens[i:i + len(prefix)] == prefix:
            del tokens[i:i + len(prefix)]
    expected = signature.replace(f"fn {name}(", "fn (", 1)
    require(tokens == signature_tokens(expected), f"{api}: signature mismatch")

    for key in ("requires", "ensures"):
        clauses = run.get(key)
        require(isinstance(clauses, list) and all(isinstance(c, str) and c.strip() for c in clauses),
                f"{api}: malformed {key}")
    coverage = run.get("coverage")
    require(run["ensures"] and isinstance(coverage, list) and len(coverage) == len(run["ensures"]),
            f"{api}: expected one coverage record per postcondition and at least one postcondition")
    for index, counts in enumerate(coverage):
        where = f"{api}.ensures[{index}]"
        expect(counts, where, failed=0)
        active = counts.get("active")
        require(type(active) is int and 0 < active <= CASES,
                f"{where}: expected 1..{CASES} active calls")
        expect(counts, where, inactive=CASES - active)


def validate(report, build):
    inventory = read_json(ROOT / "metadata/bindings.json")
    with (ROOT / "Cargo.toml").open("rb") as manifest:
        runner = tomllib.load(manifest)["workspace"]["package"]["version"]
    binding = f"{inventory['package']}@{inventory['version']}"
    expect(report, "report", schema="windows-creusot/run/2", runner=runner, binding=binding,
           outcome="no-disagreement-observed", seed=42, replay=False, shard=None)
    platform = report.get("platform")
    require(0 < build <= 0xFFFFFFFF, "expected a positive Windows build number")
    expect(platform, "platform", os="windows", arch="x86_64", major=10, minor=0,
           server=True, build=build)
    revision = platform.get("revision")
    require(type(revision) is int and 0 <= revision <= 0xFFFFFFFF, "invalid platform.revision")

    pending = {entry["id"]: entry["signature"] for entry in inventory["apis"]}
    require(pending and len(pending) == len(inventory["apis"]), "empty or duplicate inventory")
    clauses = read_json(ROOT / "metadata/clauses.json")
    require(clauses.keys() == pending.keys(), "clause inventory differs from bindings")
    runs = report.get("contracts")
    require(isinstance(runs, list), "expected contracts array")
    for index, run in enumerate(runs):
        require(isinstance(run, dict), f"contracts[{index}]: expected object")
        api = run.get("api")
        require(isinstance(api, str) and api in pending, f"unexpected or duplicate API {api!r}")
        check_contract(run, pending.pop(api))
        expect(run, api, **clauses[api])
    require(not pending, f"missing APIs: {', '.join(pending)}")
    count = sum(len(run["ensures"]) for run in runs)
    return (f"Windows {build}.{revision} x86_64 | {len(runs)} APIs | "
            f"{CASES * len(runs)} calls | {count} active postconditions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("--expect-build", required=True, type=int)
    args = parser.parse_args()
    try:
        print(validate(read_json(args.report), args.expect_build))
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
