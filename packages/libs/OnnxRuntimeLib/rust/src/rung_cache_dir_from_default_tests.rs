// codechi:test zit
use std::path::{Path, PathBuf};

use super::rung_cache_dir_from_default;
use crate::{ComputeUnit, OnnxRuntimeError};

#[test]
fn a_default_cache_error_reaches_only_the_cached_rungs() {
    let ok = || Ok(PathBuf::from("/caches/onnx-coreml"));
    let not_created = || OnnxRuntimeError::CacheDirNotCreated {
        path: PathBuf::from("/caches/onnx-coreml"),
        message: "permission denied".to_string(),
    };
    let not_utf8 = || OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from("/caches/onnx-coreml"));
    let rows: [(&str, ComputeUnit, Result<PathBuf, OnnxRuntimeError>, Result<Option<&Path>, OnnxRuntimeError>); 9] = [
        ("cpu ok", ComputeUnit::Cpu, ok(), Ok(None)),
        ("cpu not created", ComputeUnit::Cpu, Err(not_created()), Ok(None)),
        ("cpu not utf8", ComputeUnit::Cpu, Err(not_utf8()), Ok(None)),
        ("gpu not created", ComputeUnit::Gpu, Err(not_created()), Err(not_created())),
        ("gpu not utf8", ComputeUnit::Gpu, Err(not_utf8()), Err(not_utf8())),
        ("ane not created", ComputeUnit::NeuralEngine, Err(not_created()), Err(not_created())),
        ("ane not utf8", ComputeUnit::NeuralEngine, Err(not_utf8()), Err(not_utf8())),
        ("gpu ok", ComputeUnit::Gpu, ok(), Ok(Some(Path::new("/caches/onnx-coreml")))),
        ("ane ok", ComputeUnit::NeuralEngine, ok(), Ok(Some(Path::new("/caches/onnx-coreml")))),
    ];
    for (row, unit, cache, expected) in &rows {
        assert_eq!(rung_cache_dir_from_default(*unit, cache), *expected, "{row}");
    }

    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let non_utf8_path = || PathBuf::from(OsStr::from_bytes(b"/caches/onnx\xffcoreml"));
        let rows: [(ComputeUnit, Result<PathBuf, OnnxRuntimeError>, Result<Option<&Path>, OnnxRuntimeError>); 3] = [
            (ComputeUnit::Cpu, Ok(non_utf8_path()), Ok(None)),
            (ComputeUnit::Gpu, Ok(non_utf8_path()), Err(OnnxRuntimeError::CacheDirNotUtf8(non_utf8_path()))),
            (ComputeUnit::NeuralEngine, Ok(non_utf8_path()), Err(OnnxRuntimeError::CacheDirNotUtf8(non_utf8_path()))),
        ];
        for (unit, cache, expected) in &rows {
            assert_eq!(rung_cache_dir_from_default(*unit, cache), *expected, "{unit:?}");
        }
    }
}
