// `SignalRecord`: the scheduler's per-signal state, and its report.

use std::collections::HashMap;

use crate::brain::scheduler::api::*;

/// Per-signal record. All per-signal state lives in one struct keyed by
/// SignalID, which keeps borrow patterns simple.
pub(super) struct SignalRecord {
    pub(super) spec: SignalSpec,
    pub(super) state: SignalState,
    pub(super) last_run_at: Option<i64>,
    pub(super) last_emitted_at: Option<i64>,
    pub(super) emission_count: u64,
    pub(super) recent_diagnostics: Vec<DiagnosticReport>,
    pub(super) recent_outcomes: Vec<SignalRouteOutcome>,
    #[allow(clippy::type_complexity)]
    // subscriber closure type is intentional — factoring into a type alias would obscure the contract
    pub(super) subscribers: HashMap<SubscriptionID, Box<dyn Fn(&SignalEmission) + Send + Sync>>,
}

impl SignalRecord {
    pub(super) fn report(&self, id: SignalID) -> SignalReport {
        SignalReport {
            signal_id: id,
            name: self.spec.name.clone(),
            trigger_tag: trigger_tag(&self.spec.trigger).to_string(),
            state: self.state.clone(),
            last_run_at_nanos: self.last_run_at,
            last_emitted_at_nanos: self.last_emitted_at,
            emission_count: self.emission_count,
            recent_diagnostics: self.recent_diagnostics.clone(),
            recent_outcomes: self.recent_outcomes.clone(),
            concurrency_policy: self.spec.concurrency_policy,
        }
    }
}
