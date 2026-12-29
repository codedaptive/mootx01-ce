//! `run_theta_cycle_entry`: the REM-THETA entry of the dream run's REM
//! dispatch table.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::rem_cycle_table::RemCycleKind;
use neuron_kit::{DreamingDaemon, EstateDreamingSink};

use super::open_dream_reader::open_dream_reader;
use super::{epoch_secs_to_iso8601, DreamRunError};

/// Run REM-THETA when its 24 h cadence is due, over a fresh reader with the
/// 24 h recall window and a fresh sink.
///
/// Returns `Some(proposals offered to the sink)` when the reader was built and
/// the cycle ran, and `None` when THETA was not due or its reader build failed
/// other than by a closed estate (the cycle is skipped).
///
/// # Errors
///
/// `EstateNotOpen` with the step "dreaming cycle" when the reader finds the
/// estate not open.
pub(super) fn run_theta_cycle_entry(
    dreaming: &mut DreamingDaemon,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    name: &str,
    now_epoch_secs: f64,
    now_str: &str,
    now_ms: i64,
) -> Result<Option<usize>, DreamRunError> {
    if !dreaming.theta_due(now_epoch_secs) {
        eprintln!("mootx01 dream: {name} not due — skipping");
        return Ok(None);
    }
    // Build a fresh reader with the 24 h window for THETA, distinct from the
    // 30 s ALPHA window; `now_str` is already the ISO8601 form of
    // `now_epoch_secs`.
    let theta_since_secs = now_epoch_secs - DreamingDaemon::THETA_CADENCE_SECS;
    let theta_since_str = epoch_secs_to_iso8601(theta_since_secs);
    let Some(theta_reader) =
        open_dream_reader(RemCycleKind::Theta, coord, handle, &theta_since_str, now_str, now_epoch_secs)?
    else {
        return Ok(None);
    };
    let mut theta_sink = EstateDreamingSink::new(coord, *handle, now_ms);
    let Some(report) = dreaming.run_theta_cycle(now_epoch_secs, &theta_reader, &mut theta_sink) else {
        eprintln!("mootx01 dream: {name} ran — no used drawers in 24h window");
        return Ok(Some(0));
    };
    if !theta_sink.write_errors.is_empty() {
        eprintln!("mootx01 dream: REM-THETA sink errors: {:?}", theta_sink.write_errors);
    }
    eprintln!("mootx01 dream: {name} complete — {} proposal(s)", report.proposals_emitted.len());
    Ok(Some(report.proposals_emitted.len()))
}
