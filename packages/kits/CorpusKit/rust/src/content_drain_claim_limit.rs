// content_drain_claim_limit.rs: `content_drain_claim_limit`, one function declared once per seam-feature configuration; the two cfg variants are one symbol.
//! The content drain's claim limit in force, and its test seam.
//!
//! Each content drain pass claims at most this many jobs (a positive job
//! count). Production always uses `CONTENT_DRAIN_CLAIM_LIMIT`. With the
//! `test-seams` feature (CorpusKit's own tests) or `canonical-test-seams`
//! (GeniusLocusKit's `test-seams` turns on `corpus-kit/canonical-test-seams`,
//! which is how AriaMcpKit's and GLK's tests reach it) a test may lower the
//! limit for the calling thread only, so a small backlog spans several
//! passes; the Swift twin is `CorpusContentEngine.contentDrainClaimLimitForTests`
//! (a task-local).
//!
//! The drain worker runs on its own thread, so the value in force on the
//! thread that mounts the ingest queue is captured at mount and installed on
//! the worker thread: it governs that queue's drain worker for its life. A
//! direct drain call reads the value on the caller's thread.
#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
use crate::carried_claim_limit::CarriedClaimLimit;
use crate::content_engine_queue::CONTENT_DRAIN_CLAIM_LIMIT;

/// The most jobs one drain pass on this thread claims.
#[cfg(not(any(feature = "test-seams", feature = "canonical-test-seams")))]
pub(crate) fn content_drain_claim_limit() -> usize {
    CONTENT_DRAIN_CLAIM_LIMIT
}

/// The most jobs one drain pass on this thread claims: the thread's scoped
/// override when one is set, else the production limit.
#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
pub(crate) fn content_drain_claim_limit() -> usize {
    CarriedClaimLimit::capture().0.unwrap_or(CONTENT_DRAIN_CLAIM_LIMIT)
}

#[cfg(test)]
mod tests;
