// codechi:test zut
use std::path::{Path, PathBuf};
use super::{ModelPackageReceipt, ModelPackageReceiptError};

fn invalid(reason: &str) -> ModelPackageReceiptError {
    ModelPackageReceiptError::Invalid(format!("model package receipt {reason}"))
}

/// Swift twin: `ModelPackageReceiptTests` "a member or judge receipt reads its measured peak".
#[test]
fn a_member_or_judge_receipt_reads_its_measured_peak() {
    assert_eq!(ModelPackageReceipt::from_slice(br#"{"schema_version":1,"measured_peak_bytes":517996544,"runs":3,"method":"m"}"#).unwrap(),
        ModelPackageReceipt { measured_peak_bytes: 517_996_544 });
    for (bytes, reason) in [(&br#"{"schema_version":2,"measured_peak_bytes":1}"#[..], "schema is unsupported"),
                            (br#"{"schema_version":1}"#, "holds an empty or nonpositive value"),
                            (br#"{"schema_version":1,"measured_peak_bytes":0}"#, "holds an empty or nonpositive value"),
                            (br#"{"schema_version":1,"measured_peak_bytes":1.0}"#, "holds an empty or nonpositive value"),
                            (br#"{"schema_version":1,"measured_peak_bytes":-1}"#, "holds an empty or nonpositive value"),
                            (br#"{"schema_version":1,"measured_peak_bytes":9223372036854775808}"#, "holds an empty or nonpositive value"),
                            (br#"{"schema_version":1,"measured_peak_bytes":18446744073709551616}"#, "holds an empty or nonpositive value"),
                            (br#"[1]"#, "does not parse")] {
        assert_eq!(ModelPackageReceipt::from_slice(bytes), Err(invalid(reason)));
    }
    // A repeated key keeps its first value, as Swift's JSONSerialization does.
    assert_eq!(ModelPackageReceipt::from_slice(br#"{"schema_version":1,"measured_peak_bytes":7,"measured_peak_bytes":9}"#).unwrap(),
        ModelPackageReceipt { measured_peak_bytes: 7 });
}

/// The strict spelling every export receipt is read with: a trailing comma, a
/// byte order mark, UTF-16 or text that is not JSON does not parse.
#[test]
fn a_receipt_out_of_strict_spelling_does_not_parse() {
    for bad in [
        &br#"{"schema_version":1,"measured_peak_bytes":1,}"#[..],
        b"\xEF\xBB\xBF{\"schema_version\":1,\"measured_peak_bytes\":1}",
        b"{\0\"\0s\0\"\0:\x001\0}\0",
        br#"not json"#,
    ] {
        assert_eq!(ModelPackageReceipt::from_slice(bad), Err(invalid("does not parse")), "{}", String::from_utf8_lossy(bad));
    }
}

#[test]
fn a_model_assets_receipt_sits_beside_it_named_for_it() {
    #[cfg(unix)]
    let cases = [
        ("/m/llmlingua2-mbert/mbert-w8.aimodel", Some("/m/llmlingua2-mbert/mbert-w8.aimodel.export-receipt.json")),
        ("/m/gliclass-hf/model.safetensors", Some("/m/gliclass-hf/model.safetensors.export-receipt.json")),
        ("/", None), ("/m/x/..", None), ("/m/../x", None), ("/m/./x", None), ("m/x", None),
    ];
    #[cfg(windows)]
    let cases = [
        (r"C:\m\model.onnx", Some(r"C:\m\model.onnx.export-receipt.json")),
        (r"\\server\share\m\model.onnx", Some(r"\\server\share\m\model.onnx.export-receipt.json")),
        (r"C:\", None), (r"m\x", None), (r"..\x", None), (r"\m\x", None),
        (r"C:m\x", None), (r"C:\m\..\x", None), (r"C:\m\.\x", None), (r"C:\m\x\..", None),
    ];
    for (path, expected) in cases {
        assert_eq!(ModelPackageReceipt::path_beside(Path::new(path)), expected.map(PathBuf::from), "{path}");
    }
}
