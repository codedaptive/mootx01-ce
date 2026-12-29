use super::{refuses, CLAIM_GATE_RETRY_PAUSE};
use crate::sleep_unless_stopped;
use queuekit::{DrainLease, QueueClaimGate};
use std::sync::{atomic::AtomicBool, Arc};

pub(crate) fn refused_pass(
    gate: Option<&Arc<dyn QueueClaimGate>>,
    lease: Option<&DrainLease>,
    held_lease_at: &mut Option<f64>,
    stop: &AtomicBool,
) -> bool {
    if !refuses(gate) {
        return false;
    }
    if let (Some(lease), Some(_)) = (lease, *held_lease_at) {
        lease.release();
        *held_lease_at = None;
    }
    sleep_unless_stopped(stop, CLAIM_GATE_RETRY_PAUSE);
    true
}
