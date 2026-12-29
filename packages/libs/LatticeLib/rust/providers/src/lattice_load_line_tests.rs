// codechi:test rit
use model_runtime_kit::{ModelComputeUnit, ModelPlacement, RuntimeFailure, WalkFailure};

use super::lattice_load_line;
use crate::lattice_rung_error::LatticeRungError;
use crate::test_support::error;

fn placement(requested_unit: ModelComputeUnit, unit: ModelComputeUnit, fallback_reason: Option<&str>) -> ModelPlacement {
    ModelPlacement {
        model: "gliclass classifier".into(),
        requested_unit,
        unit,
        fallback_reason: fallback_reason.map(String::from),
    }
}

#[test]
fn lattice_load_line_logs_the_placement_or_the_failure() {
    let on_cpu = placement(ModelComputeUnit::Cpu, ModelComputeUnit::Cpu, None);
    let fell_back = placement(ModelComputeUnit::Gpu, ModelComputeUnit::Cpu, Some("gpu: unavailableBackend"));
    let failed = WalkFailure::Failed(error(RuntimeFailure::AssetMismatch, "commit failed"));
    let refused = WalkFailure::Refused("Failed to create MLModel".into());
    let no_rung = WalkFailure::NoRung("neural-engine: ONNX Runtime is not loaded: call initialize first".into());
    let rows: [(&str, Result<&ModelPlacement, &WalkFailure<LatticeRungError>>, ModelComputeUnit, &str); 5] = [
        ("cpu to cpu", Ok(&on_cpu), ModelComputeUnit::Cpu, "gliclass classifier: requested cpu, loaded on cpu"),
        (
            "gpu fell back to cpu",
            Ok(&fell_back),
            ModelComputeUnit::Gpu,
            "gliclass classifier: requested gpu, loaded on cpu (fallback: gpu: unavailableBackend)",
        ),
        (
            "every unit failed",
            Err(&failed),
            ModelComputeUnit::Gpu,
            "gliclass classifier: every unit from gpu failed: commit failed",
        ),
        (
            "the engine refused",
            Err(&refused),
            ModelComputeUnit::NeuralEngine,
            "gliclass classifier: every unit from neural-engine failed: Failed to create MLModel",
        ),
        (
            "no rung",
            Err(&no_rung),
            ModelComputeUnit::NeuralEngine,
            "gliclass classifier: every unit from neural-engine failed: neural-engine: ONNX Runtime is not loaded: call initialize first",
        ),
    ];
    for (case, loaded, from, expected) in rows {
        assert_eq!(lattice_load_line(loaded, from), expected, "{case}");
    }
}
