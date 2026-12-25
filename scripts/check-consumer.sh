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

translate complete
for goal in success truth both_ok any_error safe_end cancel_then_reuse nested_unlock semaphore_round_trip; do
    test -s "$(find "$out/complete" -name "$goal.coma" -print -quit)"
done
grep -q 'is_ok ensures' "$(find "$out/complete" -name success.coma -print -quit)"
echo 'Downstream model projections and all seven status methods translated'

# Exercise representative free functions through an unwrapped downstream binding. Check
# postconditions even when Creusot would tolerate a predicate-free declaration.
for item in 'identity MulDiv 0 7' 'surface/utf8 MultiByteToWideChar 5 5' \
            'surface/locale LCIDToLocaleName 3 5' 'surface/short htons 0 1' \
            'surface/short ntohs 0 1' 'surface/long htonl 0 1' 'surface/long ntohl 0 1' \
            'surface/status is_ok 0 1' 'surface/flags contains 0 1'; do
    read -r caller api pre post <<< "$item"
    goal=$(find "$out/complete" -path "*/$caller.coma" -print -quit)
    test -s "$goal"
    actual_pre=$(grep -oc "expl:$api requires" "$goal" || true)
    actual_post=$(grep -oc "expl:$api ensures" "$goal" || true)
    if [[ "$pre" != "$actual_pre" || "$post" != "$actual_post" ]]; then
        echo "Unexpected imported clauses for $api: requires=$actual_pre ensures=$actual_post" >&2
        exit 1
    fi
done
echo 'Imported every precondition and postcondition for seven representative native APIs'

# A caller can reference the right type but the wrong static method. Check
# the callee and its imported guarantee, independent of the caller's own goal.
for item in 'guid_reflexive Equals' 'empty_guid Empty' 'rgba_channels FromArgb'; do
    read -r caller api <<< "$item"
    goal=$(find "$out/complete" -path "*/winrt/$caller.coma" -print -quit)
    test -s "$goal"
    grep -q "= f_$api " "$goal"
    test "$(grep -oc "expl:$api ensures" "$goal")" = 1
done
echo 'Imported all three WinRT helper postconditions into independent callers'
