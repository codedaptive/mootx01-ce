//! `SerialLaneScheduler::enqueue_emissions`: HLC-stamps each emission and sends it to the signals queue.

use queuekit::{Job, JobId};

use super::{signal_stream_id, Dispatcher, SerialLaneScheduler, SignalJobEnvelope};
use crate::brain::scheduler::api::{SignalEmission, SignalID};
use crate::brain::scheduler::schedule::SchedulerError;

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Stamp each emission on the HLC and enqueue it to the shared signals
    /// queue, stopping at the first refused stamp. `now_millis` converts
    /// nanoseconds to milliseconds — the HLC physical clock is in milliseconds
    /// (substrate-types convention).
    pub(super) fn enqueue_emissions(
        &mut self,
        id: &SignalID,
        emissions: &[SignalEmission],
        now_nanos: i64,
    ) -> Result<(), SchedulerError> {
        let now_millis = now_nanos / 1_000_000;
        for emission in emissions {
            let envelope = SignalJobEnvelope::from_emission(id, emission);
            let payload = envelope.to_payload();
            // `send` refuses only with `CounterExhausted`.
            let submitted_at = self
                .hlc
                .send(now_millis)
                .map_err(|_| SchedulerError::CounterExhausted)?;
            let job = Job {
                id: JobId(uuid::Uuid::new_v4().simple().to_string()),
                stream_id: signal_stream_id(),
                submitted_at,
                priority: 50,
                payload,
                extensions: serde_json::Map::new(),
            };
            // Enqueue failures are logged but not fatal — a transient storage
            // error does not crash the signal lane; the emission is dropped and
            // the next tick will re-fire if the signal is still due.
            if let Err(e) = self.queue.send(&job) {
                eprintln!(
                    "SerialLaneScheduler: failed to enqueue signal {} emission {}: {:?}",
                    id.0,
                    emission.class_tag(),
                    e
                );
            }
        }
        Ok(())
    }
}
