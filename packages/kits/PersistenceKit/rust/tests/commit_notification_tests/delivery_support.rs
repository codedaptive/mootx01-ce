//! Delivery-wait setup: subscribe rounds, the receive timeout, and the bounded readers.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use super::support::Backend;

/// Rounds per backend in the subscribe-before-return tests.
pub(super) const SUBSCRIBE_ROUNDS: usize = 100;

/// Maximum wait for the next change, so a missed delivery fails rather than hangs.
const RECV_TIMEOUT: Duration = Duration::from_secs(10);

/// The next change on `rx`, or a panic naming the backend when none arrives.
/// Generic over the change type, so row and blob receivers share it.
pub(super) fn next_change<T>(rx: &Receiver<T>, backend: Backend) -> T {
    rx.recv_timeout(RECV_TIMEOUT)
        .unwrap_or_else(|e| panic!("{backend:?}: no change received within {RECV_TIMEOUT:?}: {e}"))
}

/// Changes per run in the R-256 item 1 cases: more than the 1,024 changes the
/// Swift streams held before R-256 made them unbounded.
pub(super) const R256_CHANGES: usize = 1_100;

/// Reads from `rx` until `count` items have arrived, then whatever else is
/// already queued. Each wait is bounded by `RECV_TIMEOUT`, so a short delivery
/// returns short and the caller's count check fails rather than hanging.
pub(super) fn read_up_to<T>(rx: &Receiver<T>, count: usize) -> Vec<T> {
    let mut out = Vec::new();
    while out.len() < count {
        match rx.recv_timeout(RECV_TIMEOUT) {
            Ok(item) => out.push(item),
            Err(_) => break,
        }
    }
    out.extend(rx.try_iter());
    out
}
