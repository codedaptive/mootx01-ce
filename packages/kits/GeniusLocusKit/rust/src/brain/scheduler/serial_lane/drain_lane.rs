// `SerialLaneScheduler::drain_lane`: claims the signals stream's jobs under the
// drain lease and applies each emission in submission order.

use queuekit::{DrainLease, ObservationStatus};

use super::{signal_stream_id, trim_retention, Dispatcher, SerialLaneScheduler, SignalJobEnvelope};
use crate::brain::scheduler::api::*;

/// Wall-clock epoch seconds for the QueueKit drain telemetry (head-of-line age).
/// This is queue INFRASTRUCTURE telemetry, not the deterministic signal engine,
/// so the wall-clock read does not violate the engine-determinism rule (which
/// governs `apply_emission` and the dispatcher, not the drain loop header).
fn drain_telemetry_now() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Drain all pending signal jobs from the queue, apply each emission, and
    /// reply `Done`.
    ///
    /// Single drainer: claims all available `"signals"` jobs in one pass, then
    /// processes each in order. The drain loop re-runs until the queue is empty
    /// so a burst enqueued during one fire_signal pass is fully processed in the
    /// same tick.
    pub(super) fn drain_lane(&mut self, now_nanos: i64) {
        // Held by another drainer → stand down. The wall clock is used
        // because the lease is infrastructure, not the deterministic engine.
        // The lease is taken out of `self` for the drain so the drain
        // body may borrow `self` mutably, and put back released afterwards.
        let lease = self.drain_lease.take();
        let held = lease.as_ref().map_or(true, |lease| lease.try_acquire(queuekit::wall_now_secs()));
        if held {
            self.drain_lane_held(now_nanos, lease.as_ref());
            if let Some(lease) = &lease {
                lease.release();
            }
        }
        self.drain_lease = lease;
    }

    fn drain_lane_held(&mut self, now_nanos: i64, lease: Option<&DrainLease>) {
        loop {
            if let Some(lease) = lease {
                lease.heartbeat(queuekit::wall_now_secs());
            }
            let claimed = match self
                .queue
                .drain_for_stream(
                    &signal_stream_id(),
                    queuekit::DEFAULT_CLAIM_BATCH_LIMIT,
                    drain_telemetry_now(),
                )
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("SerialLaneScheduler: drain_for_stream error: {:?}", e);
                    break;
                }
            };
            if claimed.is_empty() {
                break;
            }
            for (job, _session) in claimed {
                // Decode the envelope. An undecodable payload is permanently
                // corrupt; reply Blocked and move on (at-most-once semantics).
                let envelope = match SignalJobEnvelope::from_payload(&job.payload) {
                    Some(e) => e,
                    None => {
                        eprintln!(
                            "SerialLaneScheduler: corrupt job payload {}, replying Blocked",
                            job.id.0
                        );
                        let _ = self.queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
                        continue;
                    }
                };
                let (signal_id, emission) = match envelope.to_emission() {
                    Some(pair) => pair,
                    None => {
                        eprintln!(
                            "SerialLaneScheduler: unrecognized class_tag '{}' in job {}, replying Blocked",
                            envelope.class_tag, job.id.0
                        );
                        let _ = self.queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
                        continue;
                    }
                };

                self.set_state(&signal_id, SignalState::Running);

                // Thread now_nanos through apply_emission so the dispatcher can
                // forward the drain-loop timestamp to the coordinator's verb calls
                // (determinism convention: explicit `now` everywhere).
                let outcome = self.apply_emission(&signal_id, &emission, now_nanos);

                if let Some(record) = self.signals.get_mut(&signal_id) {
                    record.recent_outcomes.push(outcome);
                    trim_retention(&mut record.recent_outcomes);
                }
                if let SignalEmission::Diagnostic(ref report) = emission {
                    if let Some(record) = self.signals.get_mut(&signal_id) {
                        record.recent_diagnostics.push(report.clone());
                        trim_retention(&mut record.recent_diagnostics);
                    }
                }

                self.drain_order_log
                    .push((signal_id.clone(), emission.class_tag()));
                trim_retention(&mut self.drain_order_log);

                if let Some(record) = self.signals.get_mut(&signal_id) {
                    record.emission_count += 1;
                    record.last_emitted_at = Some(now_nanos);
                }

                if let Some(record) = self.signals.get(&signal_id) {
                    for cb in record.subscribers.values() {
                        cb(&emission);
                    }
                }

                self.set_state(&signal_id, SignalState::LastRan);

                // Reply Done — the job is fully processed. Errors here are
                // logged but not fatal: the next drain pass will not re-claim
                // an already-Done job.
                if let Err(e) = self.queue.reply(&job.id, ObservationStatus::Done, vec![]) {
                    eprintln!(
                        "SerialLaneScheduler: reply Done failed for job {}: {:?}",
                        job.id.0, e
                    );
                }
            }
        }
    }

    fn set_state(&mut self, id: &SignalID, state: SignalState) {
        if let Some(record) = self.signals.get_mut(id) {
            record.state = state;
        }
    }
}
