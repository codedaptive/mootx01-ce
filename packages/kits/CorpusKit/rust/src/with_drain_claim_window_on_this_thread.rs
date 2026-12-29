//! The claim window test seam's entry point (see `carried_claim_window`).
use crate::carried_claim_window::CarriedClaimWindow;
use crate::DrainClaimSite;
use std::sync::Arc;

/// Runs `body` with `hook` installed as the calling thread's claim window hook;
/// other threads keep their own. The hook fires in each gated loop's claim
/// window (after its pass-start ask, before its claim) for the drain workers
/// and BM25 rebuild duties mounted or started inside `body`, on their own
/// threads and for their whole lives. A loop with no claim gate never fires it.
pub fn with_drain_claim_window_on_this_thread<R>(
    hook: Arc<dyn Fn(DrainClaimSite) + Send + Sync>,
    body: impl FnOnce() -> R,
) -> R {
    CarriedClaimWindow(Some(hook)).run(body)
}
