use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::onnx_cross_encoder::OnnxCrossEncoder;
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use std::path::Path;

const MODEL: &str = "/nonexistent/onnx-cross-encoder-test/model.onnx";

#[test]
fn onnx_cross_encoder_load_refuses_a_missing_model_naming_the_path_or_a_missing_runtime_as_no_rung() {
    let result = OnnxCrossEncoder::load(Path::new(MODEL), ModelComputeUnit::Cpu, None);
    match std::env::var_os("ORT_DYLIB_PATH") {
        None => {
            let Err(WalkFailure::NoRung(reason)) = result else { panic!("not a NoRung refusal") };
            assert_eq!(reason, "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH");
        }
        Some(path) if path.is_empty() => {
            let Err(WalkFailure::NoRung(reason)) = result else { panic!("not a NoRung refusal") };
            assert_eq!(reason, "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH");
        }
        Some(_) => {
            let Err(WalkFailure::Failed(FactExtractionError::InvalidRequest(reason))) = result else { panic!("not an InvalidRequest refusal") };
            assert!(reason.starts_with("cross-encoder judge: "), "{reason}");
            assert!(reason.contains(MODEL), "{reason}");
        }
    }
}
