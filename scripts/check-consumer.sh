#!/usr/bin/env bash
# Creusot 0.16.0 and its pinned nightly must already be installed.
set -euo pipefail
cd "$(dirname "$0")/../tests/consumer"
toolchain=nightly-2026-10-26
target=x86_64-pc-windows-gnu
if [[ -z "${CREUSOT_RUSTC:-}" ]] && command -v creusot-rustc >/dev/null; then
    CREUSOT_RUSTC=$(command -v creusot-rustc)
    export CREUSOT_RUSTC
fi
sysroot=$(rustc "+$toolchain" --print sysroot)
export LD_LIBRARY_PATH="$sysroot/lib:${LD_LIBRARY_PATH:-}"
export CARGO_TARGET_DIR="$PWD/target/creusot"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

# Force a fresh translation of the client without rebuilding its dependencies.
cargo "+$toolchain" clean --locked -p win32-consumer --target "$target"
translate() {
    cargo "+$toolchain" creusot --only coma --output-dir "$out/$1" -- \
        --locked --target "$target" --no-default-features --features "$1"
}

translate verify
caller=$(find "$out/verify" -name identity.coma -print -quit)
test -s "$caller"
grep -q 'MulDiv ensures' "$caller"
grep -q '= f_MulDiv ' "$caller"
echo 'Verified downstream attachment of the MulDiv postcondition in Coma'

# The negative controls must fail for this specific call. A failed build
# caused by dependency resolution or a broken toolchain is not a pass.
for mode in unimported contracts; do
    if translate "$mode" > "$out/$mode.log" 2>&1; then
        echo "Unexpected translation success in $mode mode" >&2
        exit 1
    fi
    if ! grep -q 'calling external function .*MulDiv.* with no contract' "$out/$mode.log"; then
        cat "$out/$mode.log" >&2
        exit 1
    fi
    echo "Strict Creusot lint rejected $mode consumer"
done

translate models
for goal in success truth both_ok any_error safe_end; do
    test -s "$(find "$out/models" -name "$goal.coma" -print -quit)"
done
grep -q 'is_ok ensures' "$(find "$out/models" -name success.coma -print -quit)"
echo 'Downstream model projections and all seven status methods translated'
