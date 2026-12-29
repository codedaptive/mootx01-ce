// run_ingest_drain_loop.rs: `run_ingest_drain_loop`, the encode drain worker's loop.

use super::*;
use crate::drain_claim_gate::{refused_claim, refused_pass};
use crate::DrainClaimSite;
use queuekit::QueueClaimGate;

/// The foreground poll drain loop body. Each pass claims at most
/// `INGEST_DRAIN_CLAIM_LIMIT` encode jobs and ingests them. Positive passes
/// spin-drain without sleeping; the first empty pass publishes any deferred
/// resident index before the idle sleep. The short idle cadence is the near-
/// realtime latency floor; long enough that an idle corpus does not spin a core.
/// Exits when the stop flag is set or the corpus or queue is gone, releasing
/// the drain lease.
///
/// Each pass asks the claim gate at its start and again right before its claim;
/// a no at either ask releases a held lease and waits out the retry pause.
///
/// The queue is weak like the corpus: a worker that owned it would keep the
/// estate's queue file open after every owner let go. The worker holds it
/// strongly only while it also holds the corpus for a pass, and releases it
/// first, so a corpus `Drop` that the pass's release runs on this thread finds
/// the worker's queue handle already gone.
pub(super) fn run_ingest_drain_loop(
    corpus: Weak<Corpus>,
    queue: Weak<IngestQueue>,
    stop: Arc<AtomicBool>,
    lease: Option<DrainLease>,
    claim_gate: Option<Arc<dyn QueueClaimGate>>,
    #[cfg(test)] standby_trace: Arc<StandbyTrace>,
) {
    // Publish the deferred resident index once a burst drains to empty, not per
    // pass: while jobs keep arriving the loop spin-drains (no sleep, no publish)
    // so the index is rebuilt ONCE per burst — O(N) bulk import. A single
    // steady-state capture drains in one pass, then the next empty pass publishes
    // it, so near-realtime searchability is preserved.
    let mut pending_publish = false;
    // Single-drainer lease bookkeeping: epoch-seconds of our last confirmed
    // hold. Refresh at most every DRAIN_LEASE_HEARTBEAT_SECS while holding (not
    // on every 15 ms pass) — well inside the lease TTL so the hold never lapses.
    let mut held_lease_at: Option<f64> = None;
    while !stop.load(Ordering::SeqCst) {
        if refused_pass(claim_gate.as_ref(), lease.as_ref(), &mut held_lease_at, &stop) {
            continue;
        }
        if let Some(lease) = &lease {
            let now = wall_now_secs();
            let refresh_due = held_lease_at
                .map(|t| now - t >= DRAIN_LEASE_HEARTBEAT_SECS)
                .unwrap_or(true);
            if refresh_due {
                let entering = entered_holding(held_lease_at, now);
                if lease.try_acquire(now) {
                    held_lease_at = Some(now);
                    // Reclaim any cur rows a dead holder left behind each time this
                    // drainer enters the holding state (see `entered_holding`).
                    if entering {
                        let encode_stream = StreamId("encode".to_string());
                        // Held for this call only, before any corpus upgrade.
                        let Some(reclaim_queue) = queue.upgrade() else {
                            break;
                        };
                        let reclaimed = reclaim_queue.reclaim_in_flight_for_stream(&encode_stream);
                        drop(reclaim_queue);
                        match reclaimed {
                            Ok(n) if n > 0 => {
                                eprintln!(
                                    "mootx01 encode drain: reclaimed {} orphaned in-flight job(s) — prior drainer died mid-encode",
                                    n
                                );
                            }
                            Ok(_) => {}
                            Err(e) => {
                                eprintln!(
                                    "mootx01 encode drain: reclaim_in_flight_for_stream failed: {:?}",
                                    e
                                );
                            }
                        }
                    }
                } else {
                    // Another process holds a fresh lease — stand down as a warm
                    // standby and re-check well within the TTL so we take over
                    // promptly if it dies. (Idempotent ingest makes a rare brief
                    // two-drainer overlap during takeover harmless.) The wait
                    // wakes at once on stop so `drop_ingest_queue`'s join never
                    // waits out the interval.
                    held_lease_at = None;
                    #[cfg(test)]
                    standby_trace.record_encode();
                    sleep_unless_stopped(&stop, Duration::from_secs(3));
                    continue;
                }
            } else if let Some(held_at) = held_lease_at {
                // Heartbeat: refresh while we hold without re-acquiring.
                if now - held_at >= DRAIN_LEASE_HEARTBEAT_SECS {
                    lease.heartbeat(now);
                    held_lease_at = Some(now);
                }
            }
        }
        if refused_claim(
            DrainClaimSite::CorpusEncode, claim_gate.as_ref(), lease.as_ref(), &mut held_lease_at, &stop,
        ) {
            continue;
        }
        // One pass, one upgrade each: corpus first, then queue. Both are held
        // only while the pass works. A failed upgrade means every owner has
        // let it go, so the worker exits.
        let Some(corpus) = corpus.upgrade() else {
            break;
        };
        let Some(queue) = queue.upgrade() else {
            break;
        };
        // Errors are non-fatal: the next pass / reindex reconciles.
        let spin = matches!(corpus.drain_with_queue(&queue), Ok(n) if n > 0);
        if spin {
            // Drain the rest of the burst before publishing.
            pending_publish = true;
        } else if pending_publish {
            let _ = corpus.publish_vector_index();
            pending_publish = false;
        }
        // Queue before corpus, on both outcomes (see the loop doc).
        drop(queue);
        drop(corpus);
        if !spin {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    // Release the lease on clean exit so another process can take over without
    // waiting out the TTL.
    if let Some(lease) = &lease {
        lease.release();
    }
}
