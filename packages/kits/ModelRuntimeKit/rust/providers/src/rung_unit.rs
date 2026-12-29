use model_runtime_kit::ModelComputeUnit;
use onnx_runtime_lib::ComputeUnit;

pub fn rung_unit(unit: ModelComputeUnit) -> ComputeUnit {
    match unit {
        ModelComputeUnit::NeuralEngine => ComputeUnit::NeuralEngine,
        ModelComputeUnit::Gpu => ComputeUnit::Gpu,
        ModelComputeUnit::Cpu => ComputeUnit::Cpu,
    }
}
