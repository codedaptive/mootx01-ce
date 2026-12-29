// codechi:test rit
use crate::unit_cache_dir_from_default;
use model_runtime_kit::ModelComputeUnit;
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

#[test]
fn unit_cache_dir_from_default_maps_each_unit_to_its_rung() {
    let ok = || Ok(PathBuf::from("/caches/onnx-coreml"));
    let not_created = || OnnxRuntimeError::CacheDirNotCreated {
        path: PathBuf::from("/caches/onnx-coreml"),
        message: "permission denied".to_string(),
    };
    let rows: [(&str, ModelComputeUnit, Result<PathBuf, OnnxRuntimeError>, Result<Option<&Path>, OnnxRuntimeError>); 6] = [
        ("cpu ok", ModelComputeUnit::Cpu, ok(), Ok(None)),
        ("gpu ok", ModelComputeUnit::Gpu, ok(), Ok(Some(Path::new("/caches/onnx-coreml")))),
        ("ane ok", ModelComputeUnit::NeuralEngine, ok(), Ok(Some(Path::new("/caches/onnx-coreml")))),
        ("cpu not created", ModelComputeUnit::Cpu, Err(not_created()), Ok(None)),
        ("gpu not created", ModelComputeUnit::Gpu, Err(not_created()), Err(not_created())),
        ("ane not created", ModelComputeUnit::NeuralEngine, Err(not_created()), Err(not_created())),
    ];
    for (row, unit, default, expected) in &rows {
        assert_eq!(unit_cache_dir_from_default(*unit, default), *expected, "{row}");
    }
}
