// autonomic_governor/preference_duty.rs
//
// The `preference_duty` function.

use std::sync::{Arc, Mutex};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use crate::preference_fitter_records::preference_fitter_records;

// ── Preference producer duty ──────────────────────────────────────────────────

/// Fit per-drawer Bradley-Terry preference strengths from the estate's
/// recall-trace reward history and register them as a `PreferenceStore`, taking
/// the `unionBest` / `matrixAware` recall `preference` score column from dark to
/// live.
///
/// It reads the estate's recall-trace reward outcomes through the coordinator,
/// shapes them into the per-drawer `(label, endorsements, dismissals)` records the
/// `neuron_kit::learned_preference` fitter consumes, runs that fitter, and installs
/// the per-drawer strengths on the coordinator.
///
/// Math ownership (I-17): owns NO fitting math. Bradley-Terry is the
/// conformance-gated SubstrateML primitive surfaced by
/// `neuron_kit::learned_preference` (the `Bias` lens, anchor reduction); this
/// duty only shapes the outcomes and caches the strengths. A faithful cadence
/// wrapper of a direct `learned_preference` call on the same records.
///
/// Deterministic: a pure function of the recorded rows and `now`.
///
/// The only side effect is the store registration (idempotent re-registration
/// replaces the prior snapshot). An estate with no traces yields no records ⇒
/// `learned_preference(&[], now_epoch_secs) == []` ⇒ an empty store (every `preference_score`
/// 0.0 — correct, C-16).
///
/// Locking: takes the coordinator `Mutex` briefly — one read + one register.
/// Returns the lock-poison, read, or fit error as a string for the caller to
/// log; the governor loop continues on error (never crashes the daemon).
pub(super) fn preference_duty(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    now_str: &str,
    now_epoch_secs: f64,
) -> Result<(), String> {
    use crate::preference_producer::{compute_preference_scores, PreferenceCache};

    // ISO8601 bounds for the trace read. The lower bound is the year-0 floor,
    // so the read returns the whole retained trace history (retention is bounded
    // upstream by the prune cycle).
    // The upper bound is the tick's `now` in the millisecond form
    // (`recall_window_bound`).
    let since = "0000-01-01T00:00:00Z";

    let mut coord = coord
        .lock()
        .map_err(|e| format!("coordinator lock poisoned: {e}"))?;

    // Reads through the coordinator verb surface (B-1) — the same recall-trace
    // window read the dreaming reader uses.
    let all_traces = coord
        .recent_recall_traces(handle, since, &now_str)
        .map_err(|e| format!("recent_recall_traces failed: {e:?}"))?;

    let records = preference_fitter_records(&all_traces);
    let scores =
        compute_preference_scores(&records, now_epoch_secs).map_err(|e| format!("learned_preference failed: {e:?}"))?;

    coord.register_preference_store(handle, Arc::new(PreferenceCache::new(scores)));
    Ok(())
}
