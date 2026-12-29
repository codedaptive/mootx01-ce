// codechi:test zit
use model_runtime_kit::export_receipt::{ModelPackageReceipt, ModelPackageReceiptError, FILE_NAME};

#[test]
fn the_receipt_in_a_directory_reads_through_read_bytes() {
    let cases = [
        ("absent", None, Err(ModelPackageReceiptError::Unavailable("export receipt is missing beside the model".into())), Some("export receipt is missing beside the model")),
        ("directory", None, Err(ModelPackageReceiptError::Tampered("export receipt is not a regular file within the size bound".into())), Some("export receipt is not a regular file within the size bound")),
        ("invalid", Some(&b"not json"[..]), Err(ModelPackageReceiptError::Invalid("model package receipt does not parse".into())), Some("model package receipt does not parse")),
        ("valid", Some(&br#"{"schema_version":1,"measured_peak_bytes":7}"#[..]), Ok(ModelPackageReceipt { measured_peak_bytes: 7 }), None),
    ];
    let results: Vec<_> = cases.iter().map(|(name, bytes, _, _)| {
        let dir = std::env::temp_dir().join(format!("model-receipt-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = ModelPackageReceipt::path_in(&dir);
        if *name == "directory" {
            std::fs::create_dir_all(dir.join(FILE_NAME)).unwrap();
        }
        if let Some(bytes) = bytes {
            std::fs::write(dir.join(FILE_NAME), bytes).unwrap();
        }
        let result = ModelPackageReceipt::in_directory(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        (path, dir.join("export-receipt.json"), result)
    }).collect();
    for ((name, _, expected, message), (path, expected_path, actual)) in cases.into_iter().zip(results) {
        assert_eq!(path, expected_path, "{name}");
        if let Some(message) = message {
            assert_eq!(actual.as_ref().unwrap_err().to_string(), message, "{name}");
        }
        assert_eq!(actual, expected, "{name}");
    }
}
