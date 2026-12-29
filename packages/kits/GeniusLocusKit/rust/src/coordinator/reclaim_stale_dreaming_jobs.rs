//! `EstateCoordinator::reclaim_stale_dreaming_jobs`: Reclaim stale in-flight ("cur") dreaming jobs
//! after acquiring the dreaming DrainLease.

use super::*;

impl EstateCoordinator {
    /// Reclaim stale in-flight ("cur") dreaming jobs after acquiring the dreaming
    /// DrainLease. Called by the `mootx01 dream` command immediately after a
    /// successful `try_acquire`.
    ///
    /// A successful `try_acquire` means the prior holder is dead (lease absent or
    /// stale > TTL = 15 s), so every "dreaming" cur row in `queue.sqlite` is an
    /// orphan from a crashed prior dreamer. This resets them to "new" so the
    /// REM-ALPHA cycle below re-processes them.
    ///
    /// Non-fatal: a reclaim failure is logged and does not abort the dreaming cycle.
    /// Idempotent: content-addressed ingest makes re-processing harmless.
    pub fn reclaim_stale_dreaming_jobs(&self, handle: &EstateHandle) {
        let map = self.dreaming_queues.borrow();
        let (queue, _) = match map.get(handle) {
            Some(entry) => entry,
            None => return,
        };
        let stream = queuekit::StreamId("dreaming".to_string());
        match queue.reclaim_in_flight_for_stream(&stream) {
            Ok(n) if n > 0 => {
                eprintln!(
                    "mootx01 dream: reclaimed {} orphaned dreaming job(s) — prior dreamer died mid-cycle",
                    n
                );
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!(
                    "mootx01 dream: reclaim_in_flight_for_stream failed: {:?}",
                    e
                );
            }
        }
    }
}
