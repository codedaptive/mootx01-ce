//! The content drain claim limit test seam's entry point (see
//! `content_drain_claim_limit`).
use crate::carried_claim_limit::CarriedClaimLimit;

/// Runs `body` with the content drain claim limit set to `limit` jobs on the
/// calling thread only; other threads keep their own limit. An ingest queue
/// mounted inside `body` keeps `limit` for its drain worker's life.
pub fn with_content_drain_claim_limit_on_this_thread<R>(limit: usize, body: impl FnOnce() -> R) -> R {
    CarriedClaimLimit(Some(limit)).run(body)
}
