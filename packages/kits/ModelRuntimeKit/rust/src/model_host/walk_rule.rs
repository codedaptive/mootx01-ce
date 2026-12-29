use crate::process_policy::EngineRefusalRule;
use super::ModelComputeUnit;

pub(crate) struct WalkRule {
    pub(crate) refusal: EngineRefusalRule,
    pub(crate) start: ModelComputeUnit,
    pub(crate) refused_in_process: fn() -> bool,
    pub(crate) note_refusal: fn(),
}
