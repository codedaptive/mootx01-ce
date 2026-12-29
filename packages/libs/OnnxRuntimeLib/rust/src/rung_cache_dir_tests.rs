// codechi:test zit
use std::path::Path;

use super::rung_cache_dir;
use crate::{ComputeUnit, OnnxRuntimeError};

#[test]
fn only_a_given_non_cpu_cache_dir_is_checked() {
    let dir = Some(Path::new("/caches/onnx-coreml"));
    let rows: [(ComputeUnit, Option<&Path>, Result<Option<&str>, OnnxRuntimeError>); 6] = [
        (ComputeUnit::Cpu, None, Ok(None)),
        (ComputeUnit::Cpu, dir, Ok(None)),
        (ComputeUnit::Gpu, None, Ok(None)),
        (ComputeUnit::NeuralEngine, None, Ok(None)),
        (ComputeUnit::Gpu, dir, Ok(Some("/caches/onnx-coreml"))),
        (ComputeUnit::NeuralEngine, dir, Ok(Some("/caches/onnx-coreml"))),
    ];
    for (unit, cache_dir, expected) in rows {
        assert_eq!(rung_cache_dir(unit, cache_dir), expected, "{unit:?} {cache_dir:?}");
    }
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::path::PathBuf;

        let cache_dir = Path::new(OsStr::from_bytes(b"/caches/onnx\xffcoreml"));
        let not_utf8 = || Err(OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from(OsStr::from_bytes(b"/caches/onnx\xffcoreml"))));
        let rows: [(ComputeUnit, Result<Option<&str>, OnnxRuntimeError>); 3] =
            [(ComputeUnit::Cpu, Ok(None)), (ComputeUnit::Gpu, not_utf8()), (ComputeUnit::NeuralEngine, not_utf8())];
        for (unit, expected) in rows {
            assert_eq!(rung_cache_dir(unit, Some(cache_dir)), expected, "{unit:?}");
        }
    }
}
