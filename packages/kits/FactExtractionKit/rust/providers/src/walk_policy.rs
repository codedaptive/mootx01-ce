use model_runtime_kit::process_policy::{self, EngineRefusalRule};

pub(crate) struct WalkPolicy {
    pub(crate) rule: EngineRefusalRule,
    pub(crate) refused_in_process: fn() -> bool,
    pub(crate) note_refusal: fn(),
}

impl WalkPolicy {
    pub(crate) fn process() -> Self {
        Self {
            rule: process_policy::engine_refusal_rule(),
            refused_in_process: process_policy::engine_refused_in_process,
            note_refusal: process_policy::note_engine_refusal,
        }
    }
}

#[cfg(test)]
#[path = "walk_policy_tests.rs"]
mod tests;
