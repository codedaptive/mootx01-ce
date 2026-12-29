use queuekit::QueueClaimGate;
use std::sync::Arc;

pub(crate) fn refuses(gate: Option<&Arc<dyn QueueClaimGate>>) -> bool {
    gate.is_some_and(|gate| !gate.may_claim())
}
