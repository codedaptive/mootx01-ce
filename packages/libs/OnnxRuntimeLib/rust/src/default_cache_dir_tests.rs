// codechi:test zit
use crate::OnnxRuntimeError;

use super::created;

#[test]
fn a_non_utf8_cache_dir_is_refused_before_it_is_created() {
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::path::PathBuf;

        let cache_dir = PathBuf::from(OsStr::from_bytes(b"/caches/onnx\xffcoreml"));
        match created(cache_dir.clone()) {
            Err(OnnxRuntimeError::CacheDirNotUtf8(path)) => {
                assert_eq!(path.as_os_str().as_bytes(), b"/caches/onnx\xffcoreml")
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(!cache_dir.exists());
    }
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;

        let cache_dir = std::path::PathBuf::from(OsString::from_wide(&[0xD800]));
        match created(cache_dir.clone()) {
            Err(OnnxRuntimeError::CacheDirNotUtf8(path)) => assert_eq!(path, cache_dir),
            other => panic!("unexpected {other:?}"),
        }
        assert!(!cache_dir.exists());
    }
}
