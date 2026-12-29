//! `run_rem_cycles`: the REM half of one `mootx01 dream` run — every due
//! cycle of the shared REM dispatch table over the locked coordinator.

use std::sync::Mutex;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::estate_manifest_policy_store::EstateManifestDreamingPolicyStore;
use neuron_kit::rem_cycle_table::{RemCycleKind, rem_cycle_table};
use neuron_kit::{EstateDreamingSink, RecallTraceRewardSource};

use super::alpha_window_since::alpha_window_since;
use super::open_alpha_reader::open_alpha_reader;
use super::run_beta_cycle_entry::run_beta_cycle_entry;
use super::run_omega_cycle_entry::run_omega_cycle_entry;
use super::run_theta_cycle_entry::run_theta_cycle_entry;
use super::{epoch_secs_to_iso8601, run_with_dreaming_state, DreamRunError, DreamRunResult};

/// Run every due REM cycle over the locked coordinator and return what ran.
///
/// The lock is held for the whole call because `EstateDreamingReader` holds a
/// `&EstateCoordinator` reference — the borrow cannot outlive the lock. The
/// guard drops on return, before the batches lock the coordinator again.
///
/// # Errors
///
/// - `CoordinatorLockPoisoned` if the coordinator lock is poisoned.
/// - `EstateNotOpen` with the step "policy restore" if the run's one dreaming
///   policy read, before any cycle, finds the estate not open; no cycle runs
///   and nothing is saved.
/// - `EstateNotOpen` with the step "dreaming cycle" if the ALPHA, THETA or
///   OMEGA reader finds the estate not open; no later cycle runs. The error
///   passes the daemon state save on its way out.
///
/// Any other policy read error prints Swift's policy-restore warning line and
/// runs the cycles on the spec defaults, except a due REM-BETA, which prints
/// its own warning line and is skipped (`run_beta_cycle_entry`). Any other
/// reader error prints Swift's `runDreamStage` warning line
/// (`open_dream_reader`) and skips that cycle only; the later cycles still run.
pub(super) fn run_rem_cycles(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    estate_path: &str,
    now_epoch_secs: f64,
    session_id: &str,
) -> Result<DreamRunResult, DreamRunError> {
    #[cfg(feature = "test-seams")]
    super::record_dream_step("dreaming cycle");
    let coord = coord.lock().map_err(|e| DreamRunError::CoordinatorLockPoisoned(e.to_string()))?;

    // Force-mount the dreaming queue so `dreaming_queue_pending_count_for_gate`
    // returns a real count from the persistent queue.sqlite rather than None.
    // The queue is normally lazy-mounted on the first external-origin recall event,
    // which has not fired in this session.
    coord.mount_dreaming_queue(handle);

    // On-mount crash recovery: reclaim any stale "dreaming" cur
    // jobs left by a prior dream process that died mid-cycle. The DrainLease
    // was acquired by the CALLER (`mootx01 dream` command) before calling this
    // function — a successful try_acquire is the structural guarantee that the
    // prior holder is dead, so every cur row is an orphan. Resetting them to
    // "new" here means the REM-ALPHA cycle below will re-process them.
    coord.reclaim_stale_dreaming_jobs(handle);

    // §12.2 REM-ALPHA gate: probe the dreaming queue depth.
    // None  → queue could not be mounted — ALPHA skipped; THETA/BETA/OMEGA may still run.
    // Some(0) → queue empty — ALPHA skipped; THETA/BETA/OMEGA may still run.
    // Some(n>0) → queue has items; proceed with ALPHA.
    let alpha_pending = coord.dreaming_queue_pending_count_for_gate(handle);
    match alpha_pending {
        None => eprintln!("mootx01 dream: dreaming queue not mountable for estate {estate_path} — REM-ALPHA skipped"),
        Some(0) => eprintln!("mootx01 dream: dreaming queue is empty for estate {estate_path} — REM-ALPHA skipped"),
        Some(n) => eprintln!("mootx01 dream: {n} dreaming job(s) pending — REM-ALPHA will run"),
    }
    let alpha_queue_ready = alpha_pending.map_or(false, |n| n > 0);

    // Build the sink for ALPHA over the locked coordinator.
    // `now_str` is the upper bound of the recall-trace reward window; ISO8601
    // format matches the substrate's TEXT date convention.
    // The sinks take epoch milliseconds; the daemon cycle methods and
    // `EstateDreamingReader::new` take f64 seconds. This is the one
    // seconds-to-milliseconds conversion for every sink of the REM cycles.
    let now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs);
    let now_str = epoch_secs_to_iso8601(now_epoch_secs);

    let mut sink = EstateDreamingSink::new(&coord, *handle, now_ms);

    // Construct the manifest-backed policy store the daemon is built from.
    // It reads and writes the estate manifest through GeniusLocusKit `meta`/`set_meta`
    // on the coordinator this function already holds locked, so it takes the guard's
    // `&EstateCoordinator` (the `Arc<Mutex<_>>` form would lock it again).
    let mut policy_store = EstateManifestDreamingPolicyStore::new(&*coord, *handle);

    // ── REM dispatch table ─────────────────────────────
    // Iterate the shared table. ALPHA runs through `run_cycle`, the
    // unconditional single-cycle path, only when the queue gate above passed
    // and its reader built. THETA/BETA/OMEGA are cadence-gated; THETA and
    // OMEGA each build a fresh reader and sink with their own window; a due
    // BETA is skipped when the policy read failed. A closed estate at the
    // ALPHA, THETA or OMEGA reader returns from the loop.
    let mut result = DreamRunResult::nothing_ran();

    // `run_with_dreaming_state` reads the policy once (a closed estate ends the
    // run here; any other read error runs the loop on the spec defaults and
    // reaches it as `restore_failure`), builds the daemon with the persisted
    // cycle state and bandit, runs the loop, then saves the daemon state
    // (last-run timestamps and the cycle-state changes of ALPHA, THETA, BETA
    // and OMEGA) only when it differs from the last counted save, whatever the
    // loop returned.
    run_with_dreaming_state::run_with_dreaming_state(&mut policy_store, |dreaming, restore_failure| {
        for entry in &rem_cycle_table() {
            match entry.kind {
                RemCycleKind::Alpha => {
                    let since_str = alpha_window_since(now_epoch_secs, dreaming.policy.tick_interval_ms);
                    #[cfg(feature = "test-seams")]
                    super::record_alpha_window(&since_str, &now_str);
                    let alpha_reader =
                        open_alpha_reader(alpha_queue_ready, &coord, handle, &since_str, &now_str, now_epoch_secs)?;
                    if let Some(ref reader) = alpha_reader {
                        let report = dreaming.run_cycle(now_epoch_secs, session_id, reader, &RecallTraceRewardSource, &mut sink);
                        if !sink.write_errors.is_empty() {
                            eprintln!("mootx01 dream: REM-ALPHA sink errors: {:?}", sink.write_errors);
                        }
                        eprintln!(
                            "mootx01 dream: {} complete — {} dreamed tunnel pair(s), {} candidate(s), {} suppressed",
                            entry.name,
                            report.dreamed_tunnel_pairs.len(),
                            report.candidates_considered,
                            report.suppressed_duplicates,
                        );
                        result.record_alpha(&report);
                    }
                }
                RemCycleKind::Theta => {
                    if let Some(proposals) =
                        run_theta_cycle_entry(dreaming, &coord, handle, entry.name, now_epoch_secs, &now_str, now_ms)?
                    {
                        result.theta_proposals_emitted = proposals;
                        result.theta_ran = true;
                    }
                }
                RemCycleKind::Beta => run_beta_cycle_entry(dreaming, restore_failure, &coord, handle, entry.name, now_epoch_secs),
                RemCycleKind::Omega => {
                    run_omega_cycle_entry(dreaming, &coord, handle, entry.name, now_epoch_secs, &now_str, now_ms)?;
                }
            }
        }
        Ok(())
    })?;

    Ok(result)
}
