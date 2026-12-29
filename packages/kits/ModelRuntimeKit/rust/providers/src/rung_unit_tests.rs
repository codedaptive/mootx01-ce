// codechi:test rit
use crate::rung_unit;
use model_runtime_kit::ModelComputeUnit;
use onnx_runtime_lib::ComputeUnit;

#[test]
fn rung_unit_maps_model_compute_units() {
    for (name, unit, expected) in [
        ("neural engine", ModelComputeUnit::NeuralEngine, ComputeUnit::NeuralEngine),
        ("gpu", ModelComputeUnit::Gpu, ComputeUnit::Gpu),
        ("cpu", ModelComputeUnit::Cpu, ComputeUnit::Cpu),
    ] {
        assert_eq!(rung_unit(unit), expected, "{name}");
    }
}
