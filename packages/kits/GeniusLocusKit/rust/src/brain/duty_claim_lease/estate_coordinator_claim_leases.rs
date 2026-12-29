// brain/duty_claim_lease/estate_coordinator_claim_leases.rs — the
// coordinator's take, keep, release and reclaim of duty claim leases.

use std::sync::Arc;

use super::DutyClaimLease;
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Take `kind`'s claim lease on `handle`'s queue.
    pub(crate) fn take_duty_claim_lease(&self, handle: &EstateHandle, kind: DutyKind) -> DutyClaimLease {
        let Ok(checkpoints) = self.fact_checkpoints(handle) else { return DutyClaimLease::Unavailable };
        match checkpoints.acquire_drain_lease(&queuekit::StreamId(format!("duty-claim-{}", kind.wire_name()))) {
            Ok(Some(lease)) => DutyClaimLease::Held(lease),
            Ok(None) => DutyClaimLease::HeldElsewhere,
            Err(_) => DutyClaimLease::Unavailable,
        }
    }

    /// Keep `lease` until every job in `job_ids` is completed; an empty claim
    /// drops it here.
    pub(crate) fn keep_duty_claim_lease(&self, handle: &EstateHandle, job_ids: &[queuekit::JobId], lease: queuekit::QueueCheckpointLease) {
        if job_ids.is_empty() { return; }
        let lease = Arc::new(lease);
        let mut map = self.duty_claim_leases.borrow_mut();
        let held = map.entry(*handle).or_default();
        for id in job_ids {
            held.insert(id.0.clone(), Arc::clone(&lease));
        }
    }

    /// Drop the claim lease share of a completed job.
    pub(crate) fn release_duty_claim_lease(&self, handle: &EstateHandle, job_id: &queuekit::JobId) {
        if let Some(held) = self.duty_claim_leases.borrow_mut().get_mut(handle) {
            held.remove(&job_id.0);
        }
    }

    /// Reset the in-flight jobs of every duty stream whose claim lease this
    /// process can take to new, each under its lease; a stream whose lease a
    /// live process holds is left alone. Non-fatal: a stream whose lease cannot
    /// be asked for, or whose reclaim fails, is logged and skipped. Returns the
    /// count reset.
    pub(crate) fn reclaim_unheld_duty_streams(&self, handle: &EstateHandle) -> usize {
        let mut total = 0;
        for kind in DutyKind::ALL {
            let _lease = match self.take_duty_claim_lease(handle, kind) {
                DutyClaimLease::Held(lease) => lease,
                DutyClaimLease::HeldElsewhere => continue,
                DutyClaimLease::Unavailable => {
                    eprintln!("duty {} claim lease unavailable, claims not reclaimed", kind.wire_name());
                    continue;
                }
            };
            let map = self.dreaming_queues.borrow();
            let Some((queue, _)) = map.get(handle) else { return total };
            match queue.reclaim_in_flight_for_stream(&kind.stream_id()) {
                Ok(n) => total += n,
                Err(e) => eprintln!("duty {} reclaim failed: {e:?}", kind.wire_name()),
            }
        }
        total
    }
}
