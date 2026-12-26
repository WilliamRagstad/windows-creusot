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
for goal in ceip_for_policy success truth both_ok any_error safe_end cancel_then_reuse nested_unlock semaphore_round_trip \
            cancel_can_lose single_delivery callback_once failed_operation history_preserves_identity; do
    test -s "$(find "$out/complete" -name "$goal.coma" -print -quit)"
done
grep -q 'is_ok ensures' "$(find "$out/complete" -name success.coma -print -quit)"
grep -q 'CeipIsOptedIn ensures' "$(find "$out/complete" -name ceip_for_policy.coma -print -quit)"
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

translate projection
for item in 'default_tag default' 'default_object_class default' 'copy_time clone' \
            'duplicate_bits clone' 'tag ValueType' 'array GetArray' 'get_many GetMany' 'release_bits free'; do
    read -r caller api <<< "$item"
    goal=$(find "$out/projection" -path "*/projection/$caller.coma" -print -quit)
    test -s "$goal"
    grep -q "expl:$api ensures" "$goal"
done
test "$(grep -oc 'expl:GetMany ensures #' "$out"/projection/verif/*/projection/get_many.coma)" = 2
grep -q 'expl:GetMany requires' "$out"/projection/verif/*/projection/get_many.coma
echo 'Imported namespace projection, length, trait and release clauses'
grep -q 'expl:GetHandleInformation requires' "$out"/projection/verif/*/projection/handle_flags.coma
grep -q 'expl:GetHandleInformation ensures' "$out"/projection/verif/*/projection/handle_flags.coma
grep -q 'expl:SysAllocStringLen requires' "$out"/projection/verif/*/projection/alloc_string.coma
grep -q 'named_JsonValueType' "$out"/projection/verif/*/projection/named_default.coma
echo 'Imported x64 WinMD call requirements and numeric domain predicates'
grep -q 'expl:new ensures' "$out"/projection/verif/*/projection/capture_handler.coma
grep -q 'expl:IsNumericScalar ensures' "$out"/projection/verif/*/projection/generic_getter.coma
test -s "$out"/projection/verif/*/projection/spent.coma
echo 'Imported delegate storage, generic interface and release history contracts'

# Check the actual external clauses imported by each caller. Never invoke
# either runtime or a driver from these probes.
translate call-domains
translate driver-domains
for item in 'init_icu u_init requires 3' 'zero_texture glIsTexture ensures 2' \
            'context_kind GetType ensures 1' 'empty_binding VSSetConstantBuffers requires 3' \
            'cpu_usage NdisGetCurrentProcessorCpuUsage ensures 1'; do
    read -r caller api kind count <<< "$item"
    goal=$(find "$out/call-domains" "$out/driver-domains" -path "*/domains/$caller.coma" -print -quit)
    test -s "$goal"
    pattern="expl:$api $kind"
    if ((count > 1)); then
        pattern+=" #"
    fi
    test "$(grep -oF "$pattern" "$goal" | wc -l)" -eq "$count"
done
echo 'Imported ICU, OpenGL, Direct3D and NDIS call domains'
