// codechi:test rit
use super::*;
use model_runtime_kit::RuntimeFailure;
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::PathBuf;

#[test]
fn onnx_runtime_started_ends_in_no_rung_with_the_runtime_status() {
    let rows = [
        ("started", Ok(PathBuf::from("/runtime/libonnxruntime.dylib")), Ok(())),
        ("no library path", Err(OnnxRuntimeError::NoLibraryPath),
            Err(WalkFailure::<RuntimeFailure>::NoRung("no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH".into()))),
        ("runtime status", Err(OnnxRuntimeError::OrtStatus { message: "runtime refused: detail".into() }),
            Err(WalkFailure::<RuntimeFailure>::NoRung("runtime refused: detail".into()))),
    ];
    for (name, started, expected) in rows {
        assert_eq!(onnx_runtime_started(started), expected, "{name}");
    }
}
