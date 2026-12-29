use corpus_kit::encoder::PlacementUnit;
use model_runtime_kit::ModelComputeUnit;

pub(crate) fn model_compute_unit_of(unit: PlacementUnit) -> ModelComputeUnit {
    match unit {
        PlacementUnit::NeuralEngine => ModelComputeUnit::NeuralEngine,
        PlacementUnit::Gpu => ModelComputeUnit::Gpu,
        PlacementUnit::Cpu => ModelComputeUnit::Cpu,
    }
}
