use std::collections::BTreeMap;
use std::path::PathBuf;

use onnx_runtime_lib::{initialize, open_rung_session, ComputeUnit, ListRefusalClass, RungError};

#[test]
fn model_file_refusal_class() {
    let Some(library) = std::env::var_os("ORT_DYLIB_PATH").filter(|path| !path.is_empty()).map(PathBuf::from) else {
        eprintln!("model_file_refusal_class: skipped: ORT_DYLIB_PATH is not set");
        return;
    };
    assert!(library.is_file(), "ORT_DYLIB_PATH names no file: {}", library.display());
    // A value exported by the shell could make the check below pass without a write.
    std::env::remove_var("ORT_DISABLE_TELEMETRY");
    initialize(Some(&library)).expect("the installed runtime loads");
    assert_eq!(
        std::env::var_os("ORT_DISABLE_TELEMETRY").as_deref(),
        Some(std::ffi::OsStr::new("1")),
        "the real initialize writes ORT_DISABLE_TELEMETRY=1 when it is unset"
    );

    let root = std::env::temp_dir().join(format!("onnx-runtime-lib-model-file-refusal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("create the temp model directory");
    let rows: [(&str, &str, Option<&[u8]>, ListRefusalClass, Option<&str>); 4] = [
        ("empty file", "empty.onnx", Some(&[]), ListRefusalClass::InvalidGraph, Some("ModelProto does not have a graph")),
        ("ir_version only", "ir_version.onnx", Some(&[0x08, 0x0A]), ListRefusalClass::InvalidGraph, Some("ModelProto does not have a graph")),
        ("not a model", "not_a_model.onnx", Some(b"not a model at all \xff\xfe"), ListRefusalClass::InvalidProtobuf, None),
        ("missing file", "missing.onnx", None, ListRefusalClass::NoSuchFile, None),
    ];
    let mut results = Vec::new();
    for (label, name, bytes, class, text) in rows {
        let path = root.join(name);
        if let Some(bytes) = bytes {
            std::fs::write(&path, bytes).expect("write the model file");
        }
        let result = open_rung_session(ComputeUnit::Cpu, &path, None, &BTreeMap::new(), Ok);
        if let Err(RungError::Failed { refusals, .. }) = &result {
            for refusal in refusals {
                eprintln!("model_file_refusal_class: {label}: class={:?} error={}", refusal.class, refusal.error);
            }
        }
        results.push((label, class, text, result));
    }
    std::fs::remove_dir_all(&root).expect("remove the temp model directory");

    for (label, expected_class, text, result) in results {
        let (unit, refusals) = match result {
            Err(RungError::Failed { unit, refusals }) => (unit, refusals),
            Err(error) => panic!("{label}: expected class {expected_class:?}, got error {error:?}"),
            Ok(_) => panic!("{label}: expected class {expected_class:?}, got an opened session"),
        };
        assert_eq!(unit, ComputeUnit::Cpu, "{label}: expected class {expected_class:?}, refusals {refusals:?}");
        assert_eq!(refusals.len(), 1, "{label}: expected class {expected_class:?}, refusals {refusals:?}");
        let refusal = &refusals[0];
        assert_eq!(refusal.list, "cpu", "{label}: class={:?} error={}", refusal.class, refusal.error);
        assert_eq!(refusal.class, expected_class, "{label}: class={:?} error={}", refusal.class, refusal.error);
        if let Some(text) = text {
            assert!(refusal.error.contains(text), "{label}: class={:?} error={}", refusal.class, refusal.error);
        }
    }
}
