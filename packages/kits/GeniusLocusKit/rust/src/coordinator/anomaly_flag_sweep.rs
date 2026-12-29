//! `EstateCoordinator::anomaly_flag_sweep`: Compute room-cohesion z-scores and set/clear bit 26
//! (`is_anomalous()`) on every active drawer in the estate.

use super::*;

impl EstateCoordinator {
    // MARK: - mid-run crash recovery probe

    /// Compute room-cohesion z-scores and set/clear bit 26 (`is_anomalous()`)
    /// on every active drawer in the estate.
    ///
    /// For each room with ≥ `ANOMALY_SWEEP_MIN_ROOM_SIZE` drawers:
    ///   1. Compute each drawer's mean char-3-shingle Jaccard similarity to
    ///      all OTHER drawers in the room (cohesion score) via
    ///      `substrate_ml::shingle_similarity::similarity`.
    ///   2. Derive z-scores from the room's cohesion distribution (mean, stddev)
    ///      via `substrate_ml::anomaly::AnomalyDetection::z_score`.
    ///   3. Set bit 26 on drawers whose cohesion z-score ≤ −threshold
    ///      (low-cohesion outlier); clear bit 26 on all others in the room.
    ///
    /// Rooms with fewer than `ANOMALY_SWEEP_MIN_ROOM_SIZE` drawers have all
    /// members' bit 26 cleared — z-score is statistically unstable with too
    /// few peers.
    ///
    /// Idempotent: `Estate::set_anomalous_flag` skips the UPDATE when the bit
    /// is already in the correct state (avoids spurious write traffic on a
    /// stable estate). Returns count of drawers whose bit 26 changed state.
    ///
    /// `now` is epoch milliseconds — deterministic clock, threaded from the
    /// caller per the no-internal-clock discipline.
    ///
    /// The resident does not call this: on a large estate it is minutes of
    /// pure compute.
    pub fn anomaly_flag_sweep(
        &self,
        handle: &EstateHandle,
        threshold: f32,
        now: i64,
    ) -> Result<usize, VerbDispatchError> {
        // The whole-estate form: every container rescored whole, every
        // roster replaced (ADR-026). The resident pays the incremental duty
        // instead.
        let estate = self.estate_for_verb(handle)?;
        let checkpoints = self.fact_checkpoints(handle).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "anomalyFlagSweep".to_string(), reason: format!("checkpoints: {e}"),
            })
        })?;
        let rooms = estate
            .room_level_fingerprints()
            .map_err(|e| remap("anomalyFlagSweep", "", e))?;
        let mut changed: usize = 0;
        for entry in &rooms {
            let containers = crate::brain::anomaly_flag_sweep::containers_of(estate, &entry.wing, &entry.room)
                .map_err(|e| remap("anomalyFlagSweep", &entry.room, e))?;
            for (container, _) in containers {
                changed += crate::brain::anomaly_flag_sweep::score_container(
                    estate, &checkpoints, &container, threshold, true, now,
                )
                .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: "anomalyFlagSweep".to_string(), reason: e.to_string(),
                }))?;
            }
        }
        Ok(changed)
    }
}
