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
# Creusot 0.16 absolute spans for cross-compiled core items can contain
# backslashes in a Coma identifier (e.g. the source of i32::MAX). Omit
# source annotations only. Keep the standard output in the attachment tests.

# Independent consumer first. A proof about its Rust code may use imported
# specifications as assumptions. It cannot certify the Windows implementation.
(
    cd tests/consumer
    cargo "+$toolchain" creusot --span-mode off --no-cache -- --target "$target" --locked --features complete
    for goal in identity ceip_for_policy success truth both_ok any_error safe_end flags status utf8 locale short long sid_bytes ascii_round_trip processor drives hour status_code conversion \
                guid_reflexive empty_guid rgba_channels cancel_then_reuse nested_unlock semaphore_round_trip \
                cancel_can_lose single_delivery callback_once failed_operation history_preserves_identity; do
        test -s "$(find verif -name "$goal.coma" -print -quit)"
    done
)
cargo "+$toolchain" creusot --span-mode off --no-cache -p windows-creusot -- \
    --target "$target" --locked --features all-models,desktop-contracts,wdk-services,projection
for lemma in contains_implies_nonempty filetime_bounds clock_bounds physical_snapshot_bounds \
             rebase shutdown_is_monotone no_local_credit_left stale_after_reuse \
             size_controls_emptiness subset_preserves_points touching_is_disjoint \
             clipping_succeeds_iff_overlap clipping_preserves_common_points union_covers_inputs \
             heap_growth_zeroes_tail discarded_cannot_lock no_extra_lock_at_limit final_unlock_revokes_address \
             mapping_range_in_bounds sharing_conflict attributes_do_not_conflict duplicate_has_distinct_lifetime \
             duplicate_keeps_access protection_blocks_close cancel_holds_both_reservations \
             completed_once packet_within_request queries_agree_on_identity query_of_same_pointer_balances \
             repeated_init_balances incompatible_apartment semaphore_overflow_preserves_state \
             semaphore_wait_consumes_one manual_event_persists auto_event_consumed \
             recursive_mutex_still_owned abandoned_mutex_transfers_ownership length_visible_to_alias \
             over_capacity_rejected length_cannot_initialize byte_consumes_one read_past_end_excluded \
             offset_preserves_extent offset_preserves_membership inflation_extent inflation_covers_input \
             clipboard_mutation_revokes clipboard_lock_blocks_close failed_cancellation_keeps_buffer lookup_settles_once \
             outcome_stable close_revokes_aliases released_once append_reports_new_count last_delete_keeps_handle free_list_once \
             revoke_entire_view no_page_after_destroy failed_search_preserves_bitmap untimed_wait_cannot_time_out \
             no_second_attempt blocked_while_in_use no_inferred_success; do
    test -s "$(find verif -name "$lemma.coma" -print -quit)"
done
