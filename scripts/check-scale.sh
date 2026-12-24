#!/usr/bin/env bash
# Synthetic capacity test. No Windows API calls and no runner registration.
set -euo pipefail
cd "$(dirname "$0")/.."
toolchain=nightly-2026-10-26
if [[ -z "${CREUSOT_RUSTC:-}" ]] && command -v creusot-rustc >/dev/null; then
    CREUSOT_RUSTC=$(command -v creusot-rustc)
    export CREUSOT_RUSTC
fi
sysroot=$(rustc "+$toolchain" --print sysroot)
export LD_LIBRARY_PATH="$sysroot/lib:${LD_LIBRARY_PATH:-}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/scale}"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
python3 scripts/check-scale.py generate "$out"
(
    cd "$out"
    cargo "+$toolchain" creusot --only coma -p scale-client --output-dir "$out/results" -- \
        --target x86_64-pc-windows-gnu
)
python3 scripts/check-scale.py inspect "$out/results"
