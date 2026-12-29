use model_runtime_kit::ModelComputeUnit;

pub(crate) fn engine_rung_is_coreml(unit: ModelComputeUnit, on_macos: bool) -> bool {
    on_macos && unit == ModelComputeUnit::NeuralEngine
}
