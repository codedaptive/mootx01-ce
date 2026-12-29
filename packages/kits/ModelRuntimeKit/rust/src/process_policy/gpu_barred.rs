use crate::ModelComputeUnit;
use super::EngineRefusalRule;

pub fn gpu_barred(rule: EngineRefusalRule, unit: ModelComputeUnit, refused_in_process: bool) -> bool {
    unit == ModelComputeUnit::Gpu && rule == EngineRefusalRule::Wait && refused_in_process
}
