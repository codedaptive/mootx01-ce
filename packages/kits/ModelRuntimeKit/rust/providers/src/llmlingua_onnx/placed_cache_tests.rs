// codechi:test zut
use super::placed_cache::placed_cache;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

#[test]
fn placed_cache_maps_the_default_cache_dir() {
    let denied = || Err(OnnxRuntimeError::CacheDirNotCreated { path: PathBuf::from("/cache"), message: "denied".into() });
    let cause = || Err(RungFailure::Absent("model cache directory could not be created at /cache: denied".to_string()));
    for (name, unit, default, expected) in [
        ("failed default: NPU", ModelComputeUnit::NeuralEngine, denied(), cause()),
        ("failed default: GPU", ModelComputeUnit::Gpu, denied(), cause()),
        ("failed default: CPU", ModelComputeUnit::Cpu, denied(), Ok(None)),
        ("default made: NPU", ModelComputeUnit::NeuralEngine, Ok(PathBuf::from("/cache")), Ok(Some(Path::new("/cache")))),
    ] {
        assert_eq!(placed_cache(unit, &default), expected, "{name}");
    }
}
