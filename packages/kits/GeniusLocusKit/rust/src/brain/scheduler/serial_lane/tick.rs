// `SerialLaneScheduler::tick` and `request_fire`: deciding which signals are
// due, firing them and draining the lane.

use std::time::Duration;

use super::{Dispatcher, SerialLaneScheduler};
use crate::brain::scheduler::api::*;
use crate::brain::scheduler::schedule::SchedulerError;

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Advance the scheduler at `now_nanos`. Interval-due signals have their
    /// emit closures invoked; returned emissions are enqueued to the signals
    /// lane; the lane drains serially in submission order via the queue.
    ///
    /// When the HLC refuses a stamp while a signal fires, that emission is not
    /// enqueued, the signal's state goes back to what it was before the fire,
    /// its `last_run_at` is not advanced, and no later signal fires this tick.
    /// The lane still drains what was enqueued (a drained emission sets
    /// `LastRan` as usual), then the tick returns
    /// `SchedulerError::CounterExhausted`.
    pub fn tick(&mut self, now_nanos: i64) -> Result<(), SchedulerError> {
        // Snapshot sorted IDs so the iteration order is deterministic for the
        // conformance gate.
        let mut ids: Vec<SignalID> = self.signals.keys().cloned().collect();
        ids.sort();
        let fired = ids.iter().try_for_each(|id| {
            if self.is_due(id, now_nanos) {
                self.fire_signal(id, now_nanos)
            } else {
                Ok(())
            }
        });
        self.drain_lane(now_nanos);
        fired
    }

    /// Fire an event/condition signal explicitly. A refused HLC stamp puts the
    /// signal's state back to what it was before the fire, still drains the
    /// lane, then returns `SchedulerError::CounterExhausted`.
    pub fn request_fire(&mut self, id: &SignalID, now_nanos: i64) -> Result<(), SchedulerError> {
        if !self.signals.contains_key(id) {
            return Err(SchedulerError::SignalNotRegistered(id.clone()));
        }
        let fired = self.fire_signal(id, now_nanos);
        self.drain_lane(now_nanos);
        fired
    }

    fn is_due(&self, id: &SignalID, now_nanos: i64) -> bool {
        let Some(record) = self.signals.get(id) else {
            return false;
        };
        match &record.spec.trigger {
            SignalTrigger::Interval { seconds } => {
                let Some(last) = record.last_run_at else {
                    return true;
                };
                let elapsed_nanos = now_nanos.saturating_sub(last);
                Duration::from_nanos(elapsed_nanos.max(0) as u64) >= *seconds
            }
            SignalTrigger::Event { .. } => false,
            SignalTrigger::Condition(pred) => {
                let ctx = SignalContext {
                    signal_id: id.clone(),
                    handle: self.handle.clone(),
                    now_nanos,
                    last_run_at_nanos: record.last_run_at,
                };
                (pred.evaluate)(&ctx)
            }
        }
    }

    /// Invoke the signal's emit closure and enqueue each emission as a
    /// `SignalJobEnvelope` on the shared signals queue. A refused HLC stamp
    /// stops the enqueue there: emissions already sent stay, the signal's state
    /// goes back to what it was before the fire, `last_run_at` is not advanced,
    /// and `SchedulerError::CounterExhausted` is returned.
    fn fire_signal(&mut self, id: &SignalID, now_nanos: i64) -> Result<(), SchedulerError> {
        let (last_run, prior_state, emit) = {
            let record = self.signals.get(id).expect("signal present");
            (record.last_run_at, record.state.clone(), record.spec.emit.clone())
        };
        let ctx = SignalContext {
            signal_id: id.clone(),
            handle: self.handle.clone(),
            now_nanos,
            last_run_at_nanos: last_run,
        };
        if let Some(record) = self.signals.get_mut(id) {
            record.state = SignalState::Queued;
        }
        let emissions = emit(&ctx);

        if let Err(refused) = self.enqueue_emissions(id, &emissions, now_nanos) {
            if let Some(record) = self.signals.get_mut(id) {
                record.state = prior_state;
            }
            return Err(refused);
        }

        if let Some(record) = self.signals.get_mut(id) {
            record.last_run_at = Some(now_nanos);
            if emissions.is_empty() {
                record.state = SignalState::LastRan;
            }
        }
        Ok(())
    }
}
