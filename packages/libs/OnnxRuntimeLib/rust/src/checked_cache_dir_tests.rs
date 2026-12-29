// codechi:test zit
use std::path::Path;

use super::checked_cache_dir;
use crate::OnnxRuntimeError;

#[test]
fn a_cache_dir_passes_only_as_its_exact_utf8_text() {
    let rows: [(&Path, Result<&str, OnnxRuntimeError>); 2] = [
        (Path::new("/caches/onnx-coreml"), Ok("/caches/onnx-coreml")),
        (Path::new("/caches/modèles/onnx-coreml"), Ok("/caches/modèles/onnx-coreml")),
    ];
    for (cache_dir, expected) in rows {
        assert_eq!(checked_cache_dir(cache_dir), expected, "{cache_dir:?}");
    }
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let cache_dir = Path::new(OsStr::from_bytes(b"/caches/onnx\xffcoreml"));
        match checked_cache_dir(cache_dir) {
            Err(OnnxRuntimeError::CacheDirNotUtf8(path)) => {
                assert_eq!(path.as_os_str().as_bytes(), b"/caches/onnx\xffcoreml")
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;

        let cache_dir = std::path::PathBuf::from(OsString::from_wide(&[0xD800]));
        match checked_cache_dir(&cache_dir) {
            Err(OnnxRuntimeError::CacheDirNotUtf8(path)) => assert_eq!(path, cache_dir),
            other => panic!("unexpected {other:?}"),
        }
    }
}
