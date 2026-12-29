use crate::carried_claim_window::CarriedClaimWindow;
use crate::DrainClaimSite;
use queuekit::QueueClaimGate;
use std::sync::Arc;

/// Marks the claim window of the loop named by `site`: after its pass-start
/// ask, immediately before its claim-site ask (`refused_claim`). Does nothing
/// when `gate` is `None`: an ungated loop has no window. For a gated loop it
/// fires the hook carried to this thread
/// (`with_drain_claim_window_on_this_thread`), which exists only with the
/// `test-seams` feature.
pub(super) fn open_claim_window(site: DrainClaimSite, gate: Option<&Arc<dyn QueueClaimGate>>) {
    if gate.is_some() {
        CarriedClaimWindow::open(site);
    }
}
