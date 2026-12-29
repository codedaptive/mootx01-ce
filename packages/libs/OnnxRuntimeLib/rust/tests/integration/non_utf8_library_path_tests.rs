//! Joins the public initializer with a real Linux filesystem path (SPEC I-2).
//! APFS rejects these names, so this test compiles but does not run on macOS.
//! No-record/no-ort code order is not observable here; SPEC I-2's ordering is
//! checked by source review. Only the typed refusal and no loaded runtime are asserted.
#![cfg(target_os = "linux")]

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use onnx_runtime_lib::{initialize, loaded_library_path, OnnxRuntimeError};

#[test]
fn a_real_non_utf8_library_path_is_refused_without_a_loaded_runtime() {
    // This is the only test in this target, so its process has fresh runtime state.
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("fixture timestamp")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("onnx-non-utf8-{}-{unique}", std::process::id()));
    std::fs::create_dir(&root).expect("create a new owned fixture directory");
    let outcome = std::panic::catch_unwind(|| {
        let root = root.canonicalize().expect("canonical fixture directory");
        let path = root.join(OsString::from_vec(b"libonnxruntime-\xff.so".to_vec()));
        let file = std::fs::File::create_new(&path).expect("create a real non-UTF8 file on Linux");
        drop(file);
        assert!(path.is_file(), "the path must pass the existing-file check");
        assert!(path.to_str().is_none(), "the fixture must contain invalid UTF-8 bytes");
        assert_eq!(loaded_library_path(), None);

        assert_eq!(initialize(Some(&path)), Err(OnnxRuntimeError::LibraryPathNotUtf8(path)));
        assert_eq!(loaded_library_path(), None, "a refused filename must leave no loaded runtime");
    });
    // Only this request's freshly created directory is removed, including on panic.
    std::fs::remove_dir_all(&root).expect("remove owned non-UTF8 file and fixture directory");
    if let Err(failure) = outcome {
        std::panic::resume_unwind(failure);
    }
}
