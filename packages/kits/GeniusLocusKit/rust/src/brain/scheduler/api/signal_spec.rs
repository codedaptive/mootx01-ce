// brain/scheduler/api/signal_spec.rs — the caller-supplied signal description.

use std::sync::Arc;
use std::time::Duration;

use super::{trigger_tag, ConcurrencyPolicy, ResourceCostEstimate, SignalContext, SignalEmission, SignalTrigger};

/// Caller-supplied signal description. The `emit` closure is the only
/// execution-bearing field.
#[derive(Clone)]
pub struct SignalSpec {
    pub name: String,
    pub trigger: SignalTrigger,
    pub resource_cost: ResourceCostEstimate,
    pub freshness_target: Duration,
    pub concurrency_policy: ConcurrencyPolicy,
    #[allow(clippy::type_complexity)]
    // emit closure type is intentional — factoring it into a type alias would obscure the contract
    pub emit: Arc<dyn Fn(&SignalContext) -> Vec<SignalEmission> + Send + Sync>,
}

impl std::fmt::Debug for SignalSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignalSpec")
            .field("name", &self.name)
            .field("trigger_tag", &trigger_tag(&self.trigger))
            .field("resource_cost", &self.resource_cost)
            .field("freshness_target", &self.freshness_target)
            .field("concurrency_policy", &self.concurrency_policy)
            .finish()
    }
}
