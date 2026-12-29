// codechi:test rit
use super::*;
use ModelComputeUnit::*;

const MODEL: &str = "/nonexistent/onnx-graph-test/model.onnx";

#[test]
fn open_onnx_session_reports_a_missing_library_or_cache_dir_as_an_absent_rung_without_checking() {
    assert!(std::env::var_os("ORT_DYLIB_PATH").is_none(), "this test needs ORT_DYLIB_PATH unset");
    let temp_dir = std::env::temp_dir();
    let not_created = || OnnxRuntimeError::CacheDirNotCreated { path: "/nonexistent/onnx-cache".into(), message: "denied".into() };
    let rows = [
        (Cpu, Ok(Some(temp_dir.as_path())), "refused: no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"),
        (Cpu, Ok(None), "refused: no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH"),
        (Gpu, Ok(None), "refused: model cache directory is required for the GPU rung"),
        (NeuralEngine, Ok(None), "refused: model cache directory is required for the NPU rung"),
        (Gpu, Err(not_created()), "refused: model cache directory could not be created at /nonexistent/onnx-cache: denied"),
        (NeuralEngine, Err(not_created()), "refused: model cache directory could not be created at /nonexistent/onnx-cache: denied"),
    ];
    for (unit, cache_dir, expected) in rows {
        let label = format!("{unit:?} {cache_dir:?}");
        let mut checked = false;
        let result = open_onnx_session(
            unit,
            Path::new(MODEL),
            cache_dir,
            &BTreeMap::new(),
            |reason| format!("refused: {reason}"),
            |_, _, _| {
                checked = true;
                Ok(())
            },
        );
        let Err(RungFailure::Absent(reason)) = result else { panic!("{label}: not an Absent rung") };
        assert_eq!(reason, expected, "{label}");
        assert!(!checked, "{label}");
    }
}

#[test]
fn with_error_keeps_the_variant_and_maps_the_reason() {
    let rows = [
        (RungFailure::Absent("no library".to_string()), RungFailure::Absent("refused: no library".to_string())),
        (RungFailure::Refused("engine busy".to_string()), RungFailure::Refused("refused: engine busy".to_string())),
        (RungFailure::Failed("load failed".to_string()), RungFailure::Failed("refused: load failed".to_string())),
        (RungFailure::Asset("bad graph".to_string()), RungFailure::Asset("refused: bad graph".to_string())),
    ];
    for (failure, expected) in rows {
        let input = failure.clone();
        assert_eq!(with_error(failure, |reason| format!("refused: {reason}")), expected, "{input:?}");
    }
}
