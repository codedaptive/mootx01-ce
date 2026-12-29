// Signal registration, subscriptions and reports on `SerialLaneScheduler`.

use std::collections::HashMap;

use super::{Dispatcher, SerialLaneScheduler, SignalRecord};
use crate::brain::scheduler::api::*;
use crate::brain::scheduler::schedule::SchedulerError;

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Architecture spec §7.8.5 `register_standing_signal`.
    pub fn register(&mut self, spec: SignalSpec, registered_at_nanos: i64) -> SignalID {
        let id = SignalID::generate();
        let last_run = match &spec.trigger {
            // Interval triggers schedule first run at `now + interval`, so the
            // registration time is the implicit lower bound.
            SignalTrigger::Interval { .. } => Some(registered_at_nanos),
            _ => None,
        };
        let record = SignalRecord {
            spec,
            state: SignalState::Idle,
            last_run_at: last_run,
            last_emitted_at: None,
            emission_count: 0,
            recent_diagnostics: Vec::new(),
            recent_outcomes: Vec::new(),
            subscribers: HashMap::new(),
        };
        self.signals.insert(id.clone(), record);
        id
    }

    /// Remove a standing signal and its subscriptions. Unknown IDs are a no-op.
    pub fn unregister(&mut self, id: &SignalID) -> bool {
        self.signals.remove(id).is_some()
    }

    /// Architecture spec §7.8.5 `signal_status() -> [SignalReport]`.
    /// Sorted lexically by SignalID so output order is deterministic.
    pub fn report(&self) -> Vec<SignalReport> {
        let mut ids: Vec<SignalID> = self.signals.keys().cloned().collect();
        ids.sort();
        ids.into_iter()
            .map(|id| self.signals[&id].report(id.clone()))
            .collect()
    }

    /// Architecture spec §7.8.5 `signal_subscribe`. Returns a SubscriptionID
    /// the caller passes to `unsubscribe`.
    pub fn subscribe<F>(
        &mut self,
        id: &SignalID,
        callback: F,
    ) -> Result<SubscriptionID, SchedulerError>
    where
        F: Fn(&SignalEmission) + Send + Sync + 'static,
    {
        let record = self
            .signals
            .get_mut(id)
            .ok_or_else(|| SchedulerError::SignalNotRegistered(id.clone()))?;
        let sub = SubscriptionID::generate();
        record.subscribers.insert(sub.clone(), Box::new(callback));
        Ok(sub)
    }

    /// Idempotent unsubscribe.
    pub fn unsubscribe(&mut self, id: &SignalID, sub: &SubscriptionID) {
        if let Some(record) = self.signals.get_mut(id) {
            record.subscribers.remove(sub);
        }
    }

    pub fn drain_history(&self) -> &[(SignalID, &'static str)] {
        &self.drain_order_log
    }

    pub fn open_signal_count(&self) -> usize {
        self.signals.len()
    }
}
