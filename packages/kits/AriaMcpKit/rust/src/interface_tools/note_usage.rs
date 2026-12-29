//! `note_usage`: the recall-reward mark for a drawer a dereference verb used.
use crate::dispatch::bench_clock_now;
use crate::estate_posture::EstatePosture;
use crate::surfaced_recall_ledger::SurfacedRecallLedger;

/// Note that a drawer id was "used" (acted upon) by a dereference verb.
///
/// If the id is present in the session ledger (i.e., it was surfaced by a
/// prior `moot_memory_search` in this session), call `mark_recall_used` on
/// the coordinator so the dreaming daemon's reward sweep assigns reward 1.0
/// for that drawer's trace rows.
///
/// Failures are silenced — a reward-marking failure must never break the
/// dereference verb's primary result.
pub(crate) fn note_usage(
    id: &str,
    estate: &crate::estate_registry::OpenEstate,
    ledger: &SurfacedRecallLedger,
    posture: EstatePosture,
) {
    // Frozen: the ledger still records what a search surfaced (it is
    // session memory, not estate state), but the reward mark is a
    // persistent write and is skipped.
    if posture.is_frozen() {
        return;
    }
    if let Some(entry) = ledger.get(id) {
        // Bench-clock: pins to MOOT_BENCH_EPOCH_NOW in replay; wall clock otherwise.
    let now = bench_clock_now();
        // Retention window: 30 days. `surfaced_at_secs` and `now` are epoch
        // milliseconds despite the `_secs` suffix, so the window is in ms.
        let since_ms = entry.surfaced_at_secs - 30 * 24 * 60 * 60 * 1000;
        // Millisecond form, the form `recall_trace.recalledAt` is stored and
        // compared in (LOCUSKIT_SPEC I-7): a whole-second `now` would drop a
        // trace recalled earlier in the same second.
        let since = persistence_kit::timestamp::format_iso8601(since_ms);
        let now_str = persistence_kit::timestamp::format_iso8601(now);
        if let Ok(coord) = estate.coord.lock() {
            // Silently ignore errors — reward marking is best-effort.
            let _ = coord.mark_recall_used(&estate.handle, id, &since, &now_str);
        }
    }
}
