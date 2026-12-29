use super::{open_claim_window::open_claim_window, refused_pass};
use crate::DrainClaimSite;
use queuekit::{DrainLease, QueueClaimGate};
use std::sync::{atomic::AtomicBool, Arc};

/// The claim-site ask: whether `gate` refuses the claim the loop named by
/// `site` is about to make. Made after a gated loop's pass-start ask and lease
/// work, as the last step before the loop calls its claim, because the gate can
/// close while the pass does its lease work. It narrows the window between the
/// gate's answer and the claim; it does not close it. A no takes the refused pass (`refused_pass`): it releases a held
/// lease and waits out the retry pause. Never call it under a lock or inside a
/// transaction: it asks the gate and may sleep. A `None` gate answers false
/// (ungated).
pub(crate) fn refused_claim(
    site: DrainClaimSite,
    gate: Option<&Arc<dyn QueueClaimGate>>,
    lease: Option<&DrainLease>,
    held_lease_at: &mut Option<f64>,
    stop: &AtomicBool,
) -> bool {
    open_claim_window(site, gate);
    refused_pass(gate, lease, held_lease_at, stop)
}
