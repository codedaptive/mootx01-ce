// brain/anomaly_flag_sweep/anomaly_sweep_score.rs — phase 2 of a sweep batch:
// scores every container with no coordinator lock held.

use super::{score_container, AnomalyContainer, AnomalySweepWork, ANOMALY_SWEEP_DEFAULT_THRESHOLD};
use crate::coordinator::GeniusLocusKitError;

/// Phase 2 of the anomaly sweep batch: score every container in `work`.
/// Runs with NO coordinator lock held. A first scoring is O(n²) in the
/// container's size (at most 250 000 pairs); every later pass is linear in
/// the drawers that changed. Returns the containers scored, in order; a
/// scoring error stops the batch and is returned, and the containers
/// already scored are clean (their rows are written by the scoring).
pub fn anomaly_sweep_score(
    work: &AnomalySweepWork,
    now: i64,
) -> Result<Vec<AnomalyContainer>, GeniusLocusKitError> {
    let mut scored = Vec::with_capacity(work.containers.len());
    for container in &work.containers {
        score_container(&work.estate, &work.checkpoints, container, ANOMALY_SWEEP_DEFAULT_THRESHOLD, false, now)?;
        scored.push(container.clone());
    }
    Ok(scored)
}
