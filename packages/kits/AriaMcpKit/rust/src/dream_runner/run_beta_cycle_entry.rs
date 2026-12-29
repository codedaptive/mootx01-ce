//! `run_beta_cycle_entry`: the REM-BETA entry of the dream run's REM dispatch
//! table.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::dreaming_cycle::DreamingPolicyLoadError;
use neuron_kit::DreamingDaemon;

use super::beta_complete_line::beta_complete_line;
use super::beta_policy_gate::beta_policy_gate;
use super::VectorStoreHNSWAdapter;

/// Run REM-BETA (EWC prune, HNSW compact, generation reclaim) when its 7 d
/// cadence is due. When BETA is not due, nothing runs and nothing is printed.
///
/// `restore_failure` is the error of the dream run's one policy read, when it
/// failed and the run is on the spec defaults. A due BETA then prints Swift's
/// REM-BETA warning line and is skipped. Otherwise BETA runs on the daemon's
/// policy and prints its completion line.
pub(super) fn run_beta_cycle_entry(
    dreaming: &mut DreamingDaemon,
    restore_failure: Option<&DreamingPolicyLoadError>,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    name: &str,
    now_epoch_secs: f64,
) {
    if !dreaming.beta_due(now_epoch_secs) {
        return;
    }
    // A failed policy read skips a due BETA: it would otherwise prune on spec
    // defaults standing in for a policy it could not read.
    if let Some(line) = beta_policy_gate(restore_failure) {
        eprintln!("{line}");
        return;
    }
    // Wire the production reclaiming path: build an adapter over the
    // estate's live VectorStore so run_beta_cycle_with_hnsw can reclaim
    // superseded vector generations alongside the EWC prune.
    //
    // `vector_store_for` returns None when no VectorStore is
    // registered (e.g. a LocusOnly estate). In that case the
    // adapter is absent and BETA runs the base EWC prune only —
    // correct, because there are no vector generations to reclaim.
    let mut adapter_opt = coord.vector_store_for(handle).map(VectorStoreHNSWAdapter);
    dreaming.run_beta_cycle_with_hnsw(now_epoch_secs, adapter_opt.as_mut());
    eprintln!("{}", beta_complete_line(name));
}

#[cfg(test)]
#[path = "run_beta_cycle_entry_tests.rs"]
mod tests;
