// codechi:test zut
use std::ffi::{OsStr, OsString};
use super::receipt_name_beside;

#[test]
fn receipt_name_beside_appends_the_receipt_suffix() {
    for (name, expected) in [
        ("model.onnx", "model.onnx.export-receipt.json"),
        ("mbert-w8.aimodel", "mbert-w8.aimodel.export-receipt.json"),
    ] {
        assert_eq!(receipt_name_beside(OsStr::new(name)), OsString::from(expected), "{name}");
    }
}
