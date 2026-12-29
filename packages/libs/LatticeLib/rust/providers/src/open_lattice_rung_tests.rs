// codechi:test rit
use std::path::{Path, PathBuf};

use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{ComputeUnit, OnnxRuntimeError, RungError};

use super::open_lattice_rung;
use crate::lattice_rung_error::LatticeRungError;
use crate::test_support::absent;

#[test]
fn open_lattice_rung_hands_the_opener_the_cache_dir_or_none() {
    type Expected = Result<&'static str, RungFailure<LatticeRungError>>;
    type Opened = Result<&'static str, RungError>;
    let not_created = || {
        Err(OnnxRuntimeError::CacheDirNotCreated {
            path: PathBuf::from("/home/moot/Library/Caches/mootx01/models"),
            message: "Permission denied".into(),
        })
    };
    let not_created_text = "model cache directory could not be created at /home/moot/Library/Caches/mootx01/models: Permission denied";
    let rows: [(&str, ModelComputeUnit, Result<PathBuf, OnnxRuntimeError>, Opened, Vec<(ComputeUnit, Option<PathBuf>)>, Expected); 9] = [
        ("no cache dir: cpu opens without one", ModelComputeUnit::Cpu, not_created(), Ok("session"), vec![(ComputeUnit::Cpu, None)], Ok("session")),
        ("no cache dir: neural engine is absent with the cause", ModelComputeUnit::NeuralEngine, not_created(), Ok("session"), vec![], Err(absent(not_created_text))),
        ("no cache dir: gpu is absent with the cause", ModelComputeUnit::Gpu, not_created(), Ok("session"), vec![], Err(absent(not_created_text))),
        (
            "cache dir not utf-8: gpu is absent with the cause",
            ModelComputeUnit::Gpu,
            Err(OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from("/cache/models"))),
            Ok("session"),
            vec![],
            Err(absent("model cache directory is not valid UTF-8 at /cache/models")),
        ),
        (
            "cache dir not utf-8: neural engine is absent with the cause",
            ModelComputeUnit::NeuralEngine,
            Err(OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from("/cache/models"))),
            Ok("session"),
            vec![],
            Err(absent("model cache directory is not valid UTF-8 at /cache/models")),
        ),
        (
            "cache dir: neural engine opens with it",
            ModelComputeUnit::NeuralEngine,
            Ok(PathBuf::from("/cache/models")),
            Ok("session"),
            vec![(ComputeUnit::NeuralEngine, Some(PathBuf::from("/cache/models")))],
            Ok("session"),
        ),
        (
            "cache dir: gpu opens with it",
            ModelComputeUnit::Gpu,
            Ok(PathBuf::from("/cache/models")),
            Ok("session"),
            vec![(ComputeUnit::Gpu, Some(PathBuf::from("/cache/models")))],
            Ok("session"),
        ),
        ("cache dir: cpu opens without it", ModelComputeUnit::Cpu, Ok(PathBuf::from("/cache/models")), Ok("session"), vec![(ComputeUnit::Cpu, None)], Ok("session")),
        (
            "cache dir: neural engine opener failure goes through the rung failure mapping",
            ModelComputeUnit::NeuralEngine,
            Ok(PathBuf::from("/cache/models")),
            Err(RungError::Providers(OnnxRuntimeError::RuntimeNotLoaded)),
            vec![(ComputeUnit::NeuralEngine, Some(PathBuf::from("/cache/models")))],
            Err(absent("ONNX Runtime is not loaded: call initialize first")),
        ),
    ];
    for (case, unit, cache_dir, opened, expected_calls, expected) in rows {
        let mut calls = Vec::new();
        let result = open_lattice_rung(unit, Path::new("/models/lattice.onnx"), &cache_dir, |unit, dir| {
            calls.push((unit, dir.map(Path::to_path_buf)));
            opened
        });
        assert_eq!(calls, expected_calls, "{case}: opener calls");
        assert_eq!(result, expected, "{case}: result");
    }
}
