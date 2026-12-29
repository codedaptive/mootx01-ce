use crate::process_policy;
use super::{HostedPlacement, ModelComputeUnit, ModelLoadState, ModelLoadStatus};

pub(super) fn placement_status(model: &str, placement: Option<HostedPlacement>) -> ModelLoadStatus {
    let unit = placement.as_ref().map(|p| p.unit);
    let reason = placement.and_then(|p| p.fallback_reason).or_else(|| {
        (process_policy::gpu_first_models().contains(model) && unit != Some(ModelComputeUnit::NeuralEngine))
            .then(|| "started GPU-first (--gpu-first)".to_string())
    }).or_else(|| process_policy::start_unit_reason(unit, process_policy::start_unit()));
    let state = if reason.is_none() { ModelLoadState::Running } else { ModelLoadState::RunningLower };
    ModelLoadStatus { model: model.into(), state, unit, reason }
}
