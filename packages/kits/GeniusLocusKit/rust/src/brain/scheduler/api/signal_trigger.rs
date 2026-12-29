// brain/scheduler/api/signal_trigger.rs — the three trigger families.

use std::time::Duration;

use super::ConditionPredicate;

/// Three families per architecture spec §11.3. Condition predicates
/// carry a name (for diagnostics) and a synchronous closure, a pure
/// function of `SignalContext`, so conformance vectors evaluate them
/// without an async runtime.
#[derive(Clone)]
pub enum SignalTrigger {
    Event { name: String },
    Interval { seconds: Duration },
    Condition(ConditionPredicate),
}
