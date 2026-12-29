//! `run_omega_cycle_entry`: the REM-OMEGA entry of the dream run's REM
//! dispatch table.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::rem_cycle_table::RemCycleKind;
use neuron_kit::{DreamingDaemon, EstateDreamingSink};

use super::open_dream_reader::open_dream_reader;
use super::{epoch_secs_to_iso8601, DreamRunError};

/// Run REM-OMEGA when its 14 d cadence is due, over a fresh reader with the
/// biweekly recall window and a fresh sink. A reader build that fails other
/// than by a closed estate skips the cycle.
///
/// # Errors
///
/// `EstateNotOpen` with the step "dreaming cycle" when the reader finds the
/// estate not open.
pub(super) fn run_omega_cycle_entry(
    dreaming: &mut DreamingDaemon,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    name: &str,
    now_epoch_secs: f64,
    now_str: &str,
    now_ms: i64,
) -> Result<(), DreamRunError> {
    if !dreaming.omega_due(now_epoch_secs) {
        eprintln!("mootx01 dream: {name} not due — skipping");
        return Ok(());
    }
    // OMEGA's reinforcement window is the biweekly cadence of recall_trace
    // (a dreamed tunnel is reinforced if its endpoints were co-recalled
    // within this window); the reader also surfaces the dreamed tunnels.
    let omega_since_secs = now_epoch_secs - DreamingDaemon::OMEGA_CADENCE_SECS;
    let omega_since_str = epoch_secs_to_iso8601(omega_since_secs);
    let Some(omega_reader) =
        open_dream_reader(RemCycleKind::Omega, coord, handle, &omega_since_str, now_str, now_epoch_secs)?
    else {
        return Ok(());
    };
    let mut omega_sink = EstateDreamingSink::new(coord, *handle, now_ms);
    let _ = dreaming.run_omega_cycle(now_epoch_secs, &omega_reader, &mut omega_sink);
    if !omega_sink.write_errors.is_empty() {
        eprintln!("mootx01 dream: REM-OMEGA sink errors: {:?}", omega_sink.write_errors);
    }
    eprintln!("mootx01 dream: {name} complete — retired unreinforced dreamed tunnels");
    Ok(())
}
