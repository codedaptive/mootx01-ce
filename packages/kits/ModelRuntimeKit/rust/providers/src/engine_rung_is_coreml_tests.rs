// codechi:test rit
use crate::engine_rung_is_coreml::engine_rung_is_coreml;
use model_runtime_kit::ModelComputeUnit;

#[test]
fn only_the_neural_engine_rung_on_macos_is_the_apple_engine() {
    for (name, unit, on_macos, expected) in [
        ("engine on macOS", ModelComputeUnit::NeuralEngine, true, true),
        ("engine on Windows and Linux", ModelComputeUnit::NeuralEngine, false, false),
        ("gpu on macOS", ModelComputeUnit::Gpu, true, false),
        ("gpu on Windows and Linux", ModelComputeUnit::Gpu, false, false),
        ("cpu on macOS", ModelComputeUnit::Cpu, true, false),
        ("cpu on Windows and Linux", ModelComputeUnit::Cpu, false, false),
    ] {
        assert_eq!(engine_rung_is_coreml(unit, on_macos), expected, "{name}");
    }
}
