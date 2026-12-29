// codechi:test rit
use super::check_judge_runtime;
use fact_extraction_kit::FactExtractionError;

fn reason(runtime: Option<&str>) -> Option<String> {
    match check_judge_runtime(runtime) {
        Ok(()) => None,
        Err(FactExtractionError::InvalidRequest(reason)) => Some(reason),
        Err(other) => panic!("{runtime:?}: {other:?}"),
    }
}

#[test]
fn check_judge_runtime_runs_onnx_and_refuses_every_other_runtime() {
    for (runtime, expected) in [
        (Some("onnx"), None),
        (Some("coreai"), Some("judge package is for the coreai runtime; this port runs onnx")),
        (Some("candle"), Some("judge package is for the candle runtime; this port runs onnx")),
        (Some("mlx"), Some("unsupported judge runtime")),
        (Some("ONNX"), Some("unsupported judge runtime")),
        (None, Some("judge package names no runtime")),
    ] {
        assert_eq!(reason(runtime).as_deref(), expected, "{runtime:?}");
    }
}
