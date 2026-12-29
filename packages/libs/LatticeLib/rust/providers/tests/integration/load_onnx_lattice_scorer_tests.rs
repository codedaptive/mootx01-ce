use lattice_lib_providers::load_onnx_lattice_scorer;
use model_runtime_kit::{compile_ahead::capturing_missing, ModelComputeUnit, ModelPlacements};

#[cfg(target_os = "macos")]
#[test]
fn load_onnx_lattice_scorer_skips_rungs_with_no_compiled_plan() {
    let dir = tempfile::tempdir().unwrap();
    let model = dir.path().join("model.onnx");
    let (loaded, missing) = capturing_missing(|| {
        load_onnx_lattice_scorer(&model, &ModelPlacements::default()).map(|_| ())
    });

    assert_eq!(missing, vec![ModelComputeUnit::NeuralEngine, ModelComputeUnit::Gpu]);
    assert!(loaded.is_err());
}
