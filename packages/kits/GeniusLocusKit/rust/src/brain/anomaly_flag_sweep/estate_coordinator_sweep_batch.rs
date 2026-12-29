// brain/anomaly_flag_sweep/estate_coordinator_sweep_batch.rs — the
// coordinator's dirty mark and the prepare, inline-run and settle phases of a
// sweep batch.

use super::roster_rows::{failure, mark_container_dirty, read_roster};
use super::{anomaly_sweep_score, AnomalyContainer, AnomalySweepWork};
use crate::brain::duty_queue::DutyKind;
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};

impl EstateCoordinator {
    pub(crate) fn mark_anomaly_sweep_container_dirty(
        &self,
        handle: &EstateHandle,
        container: &AnomalyContainer,
        now: i64,
    ) -> Result<(), GeniusLocusKitError> {
        let checkpoints = self.fact_checkpoints(handle)?;
        mark_container_dirty(&checkpoints, container, now)?;
        self.owe_anomaly_sweep_container(handle, container);
        Ok(())
    }

    pub fn run_anomaly_sweep_batch(
        &self,
        handle: &EstateHandle,
        limit: usize,
        now: i64,
    ) -> Result<usize, GeniusLocusKitError> {
        let work = self.anomaly_sweep_prepare(handle, limit, now)?;
        let scored = anomaly_sweep_score(&work, now)?;
        self.anomaly_sweep_settle(handle, &scored, now)
    }

    pub fn anomaly_sweep_prepare(
        &self,
        handle: &EstateHandle,
        limit: usize,
        now: i64,
    ) -> Result<AnomalySweepWork, GeniusLocusKitError> {
        match self.anomaly_sweep_listed_work(handle, limit, now)? {
            Some(work) => Ok(work),
            None => Ok(AnomalySweepWork {
                estate: self.estate_for_verb(handle).map_err(failure)?.clone(),
                checkpoints: self.fact_checkpoints(handle)?,
                containers: Vec::new(),
            }),
        }
    }

    /// Phase 3 of the anomaly sweep batch: the scored containers were
    /// written clean by the scoring itself (the roster row carries the
    /// dirty mark), so settle takes each one out of the retained owed set
    /// unless a write marked its row dirty again while it was being scored
    /// (the scoring ran with the coordinator released), and counts them.
    ///
    /// Settle also reports the pay-down to the duty census, for the inline batch and the
    /// resident's split one alike: the owed count is the retained set, and what this batch
    /// scored left it, so the count drops by that many instead of being taken again
    /// (`drain_duty` leaves the sweep's census to this, `DutyKind::settles_own_census`). A batch
    /// that scored nothing, a drop to zero, or a dirty count is counted fresh.
    pub fn anomaly_sweep_settle(
        &self,
        handle: &EstateHandle,
        scored: &[AnomalyContainer],
        _now: i64,
    ) -> Result<usize, GeniusLocusKitError> {
        let checkpoints = self.fact_checkpoints(handle)?;
        for container in scored {
            let (_, row) = read_roster(&checkpoints, &container.node_id)?;
            if !row.map(|r| r.dirty).unwrap_or(false) {
                if let Some(owed) = self.anomaly_sweep_owed.borrow_mut().get_mut(handle) {
                    owed.remove(container);
                }
            }
        }
        if scored.is_empty() {
            self.duty_batch_ran(handle, DutyKind::AnomalySweep);
        } else {
            self.duty_batch_paid(handle, DutyKind::AnomalySweep, scored.len());
        }
        Ok(scored.len())
    }
}
