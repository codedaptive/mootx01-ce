use corpus_kit::encoder::PlacementUnit;
use model_runtime_kit::ModelComputeUnit;

pub(crate) fn placement_unit_of(unit: ModelComputeUnit) -> PlacementUnit {
    match unit {
        ModelComputeUnit::NeuralEngine => PlacementUnit::NeuralEngine,
        ModelComputeUnit::Gpu => PlacementUnit::Gpu,
        ModelComputeUnit::Cpu => PlacementUnit::Cpu,
    }
}
