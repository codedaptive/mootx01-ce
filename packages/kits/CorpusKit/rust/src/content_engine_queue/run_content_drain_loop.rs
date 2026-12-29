// run_content_drain_loop.rs: `run_content_drain_loop`, the content drain worker's loop:
// the drain lease, its reclaim on entry into holding, and one pass at a time.

use super::*;
use crate::drain_claim_gate::{refused_claim, refused_pass};
use crate::{sleep_unless_stopped, DrainClaimSite};
use queuekit::QueueClaimGate;

/// Each pass asks the claim gate at its start and again after its lease work,
/// before the engine and queue are upgraded; a no at either ask releases a held
/// lease and waits out the retry pause. The claim follows the write bracket and
/// outstanding-count read in `drain_content_pass` (the gate is never asked under
/// that bracket's lock), so a gate that closes during that wait is seen by the
/// next pass.
///
/// The queue is weak for the same reason the engine is: a worker that owned
/// it would keep the estate's queue file open after every owner let go. It
/// holds the queue strongly only while it also holds the engine for a pass,
/// and releases the queue first, so an engine `Drop` that the pass's release
/// runs on this thread finds the queue already released by the worker.
pub(super) fn run_content_drain_loop(
    engine: Weak<CorpusContentEngine>,
    queue: Weak<ContentQueue>,
    terminal_completions: Arc<ContentTerminalCompletions>,
    stop: Arc<AtomicBool>,
    lease: Option<DrainLease>,
    claim_gate: Option<Arc<dyn QueueClaimGate>>,
    timers: DrainTimers,
    #[cfg(any(test, feature = "test-seams"))] lease_trace: Arc<DrainLeaseTrace>,
) {
    let refresh_secs = timers.lease_refresh_interval.as_secs_f64();
    let mut pending_publish = false;
    let mut held_lease_at: Option<f64> = None;
    let mut busy_backoff: Option<Duration> = None;
    let mut settle_owed_at: Option<i64> = None;
    while !stop.load(Ordering::SeqCst) {
        if refused_pass(claim_gate.as_ref(), lease.as_ref(), &mut held_lease_at, &stop) {
            continue;
        }
        if let Some(lease) = &lease {
            let now = wall_now_secs();
            let refresh_due = held_lease_at
                .map(|t| now - t >= refresh_secs)
                .unwrap_or(true);
            if refresh_due {
                let entering = crate::corpus_ingest_queue::entered_holding(held_lease_at, now);
                if lease.try_acquire(now) {
                    held_lease_at = Some(now);
                    if entering {
                        let Some(reclaim_queue) = queue.upgrade() else {
                            break;
                        };
                        let reclaimed =
                            reclaim_queue.reclaim_in_flight_for_stream(&content_encode_stream_id());
                        drop(reclaim_queue);
                        #[cfg(any(test, feature = "test-seams"))]
                        lease_trace.publish(|snapshot| {
                            snapshot.holding_entries += 1;
                            snapshot.reclaim_runs += 1;
                            if let Some(n) = reclaimed.as_ref().ok().and_then(|n| u64::try_from(*n).ok()) {
                                snapshot.reclaimed_jobs += n;
                            }
                        });
                        match reclaimed {
                            Ok(n) if n > 0 => {
                                eprintln!(
                                    "mootx01 content drain: reclaimed {n} orphaned in-flight job(s)"
                                );
                            }
                            Ok(_) => {}
                            Err(e) => {
                                eprintln!(
                                    "mootx01 content drain: reclaim_in_flight_for_stream failed: {e:?}"
                                );
                            }
                        }
                    }
                } else {
                    held_lease_at = None;
                    #[cfg(any(test, feature = "test-seams"))]
                    lease_trace.publish(|snapshot| snapshot.standby_polls += 1);
                    sleep_unless_stopped(&stop, timers.standby_pause);
                    continue;
                }
            } else if let Some(held) = held_lease_at {
                if wall_now_secs() - held >= refresh_secs {
                    lease.heartbeat(wall_now_secs());
                    held_lease_at = Some(wall_now_secs());
                }
            }
        }
        // Refused here, not in `content_drain_pass`: its idle pass can publish the vector index.
        if refused_claim(
            DrainClaimSite::ContentDrain, claim_gate.as_ref(), lease.as_ref(), &mut held_lease_at, &stop,
        ) {
            continue;
        }
        // One pass, one upgrade each: engine first, then queue. Both are held
        // only while the pass works. A failed upgrade means every owner has
        // let it go, so the worker exits.
        let Some(engine) = engine.upgrade() else {
            break;
        };
        let Some(queue) = queue.upgrade() else {
            break;
        };
        let end = content_drain_pass(
            &engine, &queue, &terminal_completions, &mut pending_publish, &mut busy_backoff,
            &mut settle_owed_at, claim_gate.as_ref(),
        );
        // Queue before engine, on every outcome: if this release is the
        // engine's last, its `Drop` runs here and must find the worker's queue
        // handle gone.
        drop(queue);
        drop(engine);
        match end {
            ContentPassEnd::Spin => {}
            ContentPassEnd::Pause(pause) => sleep_unless_stopped(&stop, pause),
            ContentPassEnd::Idle => std::thread::sleep(Duration::from_millis(15)),
        }
    }
    // Release the lease on exit so a successor process can take over without
    // waiting out the TTL.
    if let Some(lease) = &lease {
        lease.release();
    }
}
