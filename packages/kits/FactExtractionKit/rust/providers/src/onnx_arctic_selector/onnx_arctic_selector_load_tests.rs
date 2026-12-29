// codechi:test rit
use super::OnnxArcticSelector;
use model_runtime_kit::RuntimeFailure;

#[test]
fn load_refuses_a_bad_selector_with_the_code_the_spec_names() {
    let rows = [
        ("no selector", 0, RuntimeFailure::AssetMismatch),
        ("receipt is a directory", 1, RuntimeFailure::UnsupportedPackage),
    ];
    for (case, kind, expected) in rows {
        let directory = tempfile::tempdir().unwrap();
        let digest = if kind == 0 {
            "0000000000000000000000000000000000000000000000000000000000000000".to_string()
        } else {
            let digest = crate::test_support::OnnxSelectorFolder::default().write(directory.path());
            let receipt = directory.path().join("model.onnx.export-receipt.json");
            std::fs::remove_file(&receipt).unwrap();
            std::fs::create_dir(&receipt).unwrap();
            digest
        };
        assert_eq!(OnnxArcticSelector::load(directory.path(), &digest).err(), Some(expected), "{case}");
    }
}

#[cfg(unix)]
#[test]
fn load_refuses_a_fifo_receipt_with_the_code_the_spec_names() {
    let directory = tempfile::tempdir().unwrap();
    let digest = crate::test_support::OnnxSelectorFolder::default().write(directory.path());
    let receipt = directory.path().join("model.onnx.export-receipt.json");
    std::fs::remove_file(&receipt).unwrap();
    let path = std::ffi::CString::new(receipt.into_os_string().into_encoded_bytes()).unwrap();
    // Sound: `path` is a NUL-terminated CString that outlives the call, and mkfifo only reads it.
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o644) }, 0);
    assert_eq!(OnnxArcticSelector::load(directory.path(), &digest).err(), Some(RuntimeFailure::UnsupportedPackage), "receipt is a fifo");
}
