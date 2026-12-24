#!/usr/bin/env python3
"""Exercise all generated Windows flag checks without one enormous binding crate."""
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
if sys.platform != "win32":
    raise SystemExit("flag conformance requires a Windows host")
features = tomllib.loads((ROOT / "runner/Cargo.toml").read_text())["features"]
for shard in features["flag-tests"]:
    subprocess.run(["cargo", "test", "--locked", "-p", "windows-creusot-test",
                    "--features", shard, "--test", "flag_bindings"], cwd=ROOT, check=True)
