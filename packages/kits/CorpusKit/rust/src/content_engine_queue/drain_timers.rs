// drain_timers.rs: `DrainTimers`, the drain worker's lease timers, and their
// production defaults.
//
// Tests: the content_engine_queue::tests unit tests
// drop_returns_while_a_peer_still_holds_the_drain_lease and
// killed_peers_claim_is_reclaimed_when_the_drainer_takes_the_lease_back.

use super::*;

/// The drain worker's lease timers. `mount_ingest_queue` uses the defaults; the
/// module's tests mount with shorter ones through `mount_ingest_queue_with`, so a
/// lease handoff does not wait out the production timers.
#[derive(Clone, Copy, Debug)]
pub(super) struct DrainTimers {
    /// How long a held lease goes before the worker refreshes it: QueueKit's
    /// heartbeat cadence (`DRAIN_LEASE_HEARTBEAT_SECS`).
    pub(super) lease_refresh_interval: Duration,
    /// How long a standing-by worker waits before it re-checks the peer's lease.
    pub(super) standby_pause: Duration,
}

impl Default for DrainTimers {
    fn default() -> Self {
        Self {
            lease_refresh_interval: Duration::from_secs_f64(DRAIN_LEASE_HEARTBEAT_SECS),
            standby_pause: Duration::from_secs(3),
        }
    }
}
