use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

/// Decrements the live-worker counter when a worker thread exits, including
/// by panic, so the count never over-reports a dead thread.
pub(super) struct LiveGuard(pub(super) Arc<AtomicUsize>);
