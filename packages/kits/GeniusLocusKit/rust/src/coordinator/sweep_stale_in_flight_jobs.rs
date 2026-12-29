//! `EstateCoordinator::sweep_stale_in_flight_jobs`: Periodic GC sweep: reclaim stale in-flight jobs
//! for streams whose drainer has died without the daemon restarting (mid-run worker death case).

use super::*;

impl EstateCoordinator {
    /// Periodic GC sweep: reclaim stale in-flight jobs for streams whose drainer
    /// has died without the daemon restarting (mid-run worker death case).
    ///
    /// For each swept stream, creates a read-only probe `DrainLease` and checks
    /// `is_held_by_other(now)`. If false — no live holder — and cur rows exist for
    /// that stream, reset them to "new" so the next drain pass re-processes them.
    ///
    /// Covered here: "dreaming". `mootx01 dream` is a separate process; a killed
    /// dream process leaves its lease stale after TTL = 15 s. The "signals"
    /// stream is swept by `SerialLaneScheduler::sweep_stale_in_flight` (K-327).
    ///
    /// The "encode" stream is NOT swept here — the encode drainer is a background
    /// thread in the same resident process. When it dies, the process restarts
    /// entirely, triggering the on-mount reclaim in `run_ingest_drain_loop`.
    ///
    /// Only applies to SQLite estates — in-memory estates are single-process and
    /// never have stale cross-process leases.
    ///
    /// Non-fatal: sweep errors are logged and never propagate.
    pub fn sweep_stale_in_flight_jobs(&self, handle: &EstateHandle, now_epoch_secs: f64) {
        // Derive the estate directory for probe lease files. Only applicable to
        // SQLite-backed estates — in-memory estates need no cross-process GC.
        let storage = self.storages.get(handle);
        let sqlite_path = match storage.as_ref().map(|s| s.configuration().backend.clone()) {
            Some(BackendConfiguration::Sqlite { path, .. }) => path,
            _ => return,
        };
        let estate_dir = match Path::new(&sqlite_path).parent() {
            Some(d) => d.to_path_buf(),
            None => return,
        };

        // Stable probe owner: never heartbeats, so a deterministic name per estate
        // is fine. Using the estate UUID keeps it stable across ticks.
        let uuid_hex = handle.estate_uuid.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let probe_owner = format!("gc-probe-{uuid_hex}");

        // ── "dreaming" stream ──────────────────────────────────────────────────
        // `mootx01 dream` is a separate process; a killed dream process leaves its
        // "dreaming" lease stale after TTL. Probe and reclaim if stale.
        {
            let map = self.dreaming_queues.borrow();
            if let Some((dream_queue, _)) = map.get(handle) {
                let dream_probe = DrainLease::new(&estate_dir, "dreaming", probe_owner.clone());
                if !dream_probe.is_held_by_other(now_epoch_secs) {
                    let stream = queuekit::StreamId("dreaming".to_string());
                    match dream_queue.reclaim_in_flight_for_stream(&stream) {
                        Ok(n) if n > 0 => {
                            eprintln!(
                                "AutonomicGovernor GC sweep: reclaimed {} orphaned dreaming job(s) — prior dreamer lease stale",
                                n
                            );
                        }
                        Ok(_) => {}
                        Err(e) => {
                            eprintln!(
                                "AutonomicGovernor GC sweep: dreaming reclaim failed: {:?}",
                                e
                            );
                        }
                    }
                }
            }
        }
    }
}
