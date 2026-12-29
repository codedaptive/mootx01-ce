//! The string `ort` is given for the library path. `ort::init_from` takes the
//! path only as a string, so a canonical path that does not convert to one
//! without loss is refused here rather than converted: a lossy conversion would
//! hand `ort` a different path from the one the guard checked (R-249).

use std::path::Path;

use crate::OnnxRuntimeError;

/// The canonical path as a string, exactly as checked, or `LibraryPathNotUtf8`
/// carrying the path when it is not valid UTF-8.
pub(crate) fn checked_library_path(canonical: &Path) -> Result<&str, OnnxRuntimeError> {
    canonical.to_str().ok_or_else(|| OnnxRuntimeError::LibraryPathNotUtf8(canonical.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A non-UTF-8 path is refused without losing its original bytes.
    #[cfg(unix)]
    #[test]
    fn a_non_utf8_library_path_is_refused_by_the_guard() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::path::PathBuf;

        let name = OsStr::from_bytes(b"/opt/onnx/lib\xffonnxruntime.dylib");
        let result = checked_library_path(Path::new(name));
        assert_eq!(result, Err(OnnxRuntimeError::LibraryPathNotUtf8(PathBuf::from(name))));
        match result.unwrap_err() {
            OnnxRuntimeError::LibraryPathNotUtf8(path) => {
                assert_eq!(path.as_os_str().as_bytes(), b"/opt/onnx/lib\xffonnxruntime.dylib");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    // Valid UTF-8 paths reach the loader unchanged, including non-ASCII text.
    #[test]
    fn a_utf8_library_path_passes_the_guard_unchanged() {
        let ascii = Path::new("/opt/onnx/libonnxruntime.1.22.0.dylib");
        let non_ascii = Path::new("/opt/onnx/bibliothèque/libonnxruntime.dylib");
        assert_eq!(checked_library_path(ascii), Ok("/opt/onnx/libonnxruntime.1.22.0.dylib"));
        assert_eq!(checked_library_path(non_ascii), Ok("/opt/onnx/bibliothèque/libonnxruntime.dylib"));
        for path in [ascii, non_ascii] {
            assert_eq!(checked_library_path(path).unwrap().as_bytes(), path.as_os_str().as_encoded_bytes());
        }
    }
}
