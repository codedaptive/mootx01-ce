// brain/scheduler/api/condition_predicate.rs — a named condition-trigger closure.

use std::sync::Arc;

use super::SignalContext;

#[derive(Clone)]
pub struct ConditionPredicate {
    pub name: String,
    pub evaluate: Arc<dyn Fn(&SignalContext) -> bool + Send + Sync>,
}

impl std::fmt::Debug for ConditionPredicate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConditionPredicate")
            .field("name", &self.name)
            .finish()
    }
}
