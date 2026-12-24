#!/usr/bin/env bash
# Requires the Creusot 0.16.0 prelude, Why3find and provers.
set -euo pipefail
cd "$(dirname "$0")/.."
toolchain=nightly-2026-10-26
if [[ -z "${CREUSOT_RUSTC:-}" ]] && command -v creusot-rustc >/dev/null; then
    export CREUSOT_RUSTC
    CREUSOT_RUSTC=$(command -v creusot-rustc)
fi
sysroot=$(rustc "+$toolchain" --print sysroot)
export LD_LIBRARY_PATH="$sysroot/lib:${LD_LIBRARY_PATH:-}"
export CARGO_TARGET_DIR="$PWD/target/proofs"
target=x86_64-pc-windows-gnu

# Independent consumer first. A proof about its Rust code may use imported
# specifications as assumptions. It cannot certify the Windows implementation.
(
    cd tests/consumer
    cargo "+$toolchain" creusot --no-cache -- --target "$target" --locked --features complete
    for goal in identity success truth both_ok any_error safe_end flags status utf8 locale short long; do
        test -s "$(find verif -name "$goal.coma" -print -quit)"
    done
)
cargo "+$toolchain" creusot --no-cache -p windows-creusot -- \
    --target "$target" --locked --features all-models,all-contracts
for lemma in contains_implies_nonempty filetime_bounds clock_bounds physical_snapshot_bounds \
             rebase shutdown_is_monotone no_local_credit_left stale_after_reuse; do
    test -s "$(find verif -name "$lemma.coma" -print -quit)"
done
