use crate::ModelComputeUnit;

pub(crate) fn move_up(unit: ModelComputeUnit, requested: Option<ModelComputeUnit>, gpu_first: bool)
    -> Option<Option<ModelComputeUnit>> {
    if unit < requested.unwrap_or(ModelComputeUnit::NeuralEngine) { return None; }
    if unit == ModelComputeUnit::NeuralEngine && gpu_first { return None; }
    Some((unit != ModelComputeUnit::NeuralEngine).then_some(unit))
}
