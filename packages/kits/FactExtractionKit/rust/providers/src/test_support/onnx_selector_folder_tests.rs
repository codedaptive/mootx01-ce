// codechi:test zit
use super::OnnxSelectorFolder;

#[test]
fn onnx_selector_folder_writes_a_complete_selector() {
    let dir = tempfile::tempdir().unwrap();
    let digest = OnnxSelectorFolder::default().write(dir.path());
    let expected = [
        "selector_manifest.json",
        "templates/age.json",
        "templates/birthday.json",
        "vocab.txt",
        "model.onnx",
        "selector.weights",
        "model.onnx.export-receipt.json",
    ];
    assert_eq!(crate::onnx_arctic_selector_files(dir.path(), &digest), Ok(expected.map(String::from).to_vec()));
}
