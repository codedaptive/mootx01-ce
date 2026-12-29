//! Fixtures for the update advisor tests: a fake clock and a counting release check.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Fake clock: a base Instant plus an atomically-advanced offset.
pub(super) fn fake_clock() -> (Arc<AtomicU64>, Box<dyn Fn() -> Instant + Send + Sync>) {
    let offset_secs = Arc::new(AtomicU64::new(0));
    let base = Instant::now();
    let reader = Arc::clone(&offset_secs);
    (
        offset_secs,
        Box::new(move || base + Duration::from_secs(reader.load(Ordering::SeqCst))),
    )
}

pub(super) fn counting_check(
    result: Option<&'static str>,
) -> (
    Arc<AtomicU64>,
    Box<dyn Fn() -> Option<String> + Send + Sync>,
) {
    let probes = Arc::new(AtomicU64::new(0));
    let counter = Arc::clone(&probes);
    (
        probes,
        Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            result.map(str::to_owned)
        }),
    )
}
