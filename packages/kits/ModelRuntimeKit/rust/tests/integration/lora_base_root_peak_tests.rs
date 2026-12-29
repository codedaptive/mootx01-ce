// codechi:test zit
use model_runtime_kit::{lora_base_charge, lora_base_root_peak, InstalledModelPackage, PinnedFile};
use model_runtime_kit::export_receipt::{ModelPackageReceiptError, MAXIMUM_BYTES};

#[test]
fn lora_base_root_peak_rows() {
    let files = [60, 40].into_iter().enumerate().map(|(index, bytes)| PinnedFile {
        path: format!("file-{index}"), sha256: "c".repeat(64), bytes,
    }).collect();
    let installed = InstalledModelPackage::new(
        "base", "lora-base", "onnx", &"a".repeat(64), &format!("base@{}", "b".repeat(64)), files,
    ).unwrap();
    let rows = [
        ("root above installed", Some(500), Some(500), false),
        ("root below installed", Some(50), Some(100), false),
        ("missing", None, Some(100), false),
        ("unparsable", None, Some(100), false),
        ("no peak", None, Some(100), false),
        ("per-asset only", None, Some(100), true),
        ("root with per-asset", Some(7), Some(100), true),
        ("oversized", None, None, false),
        ("directory", None, None, false),
        #[cfg(unix)]
        ("unreadable", None, Some(100), false),
        #[cfg(unix)]
        ("symlink", None, None, false),
    ];
    for (case, expected_peak, expected_charge, assets) in rows {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("export-receipt.json");
        match case {
            "root above installed" => std::fs::write(&root, br#"{"schema_version":1,"measured_peak_bytes":500}"#).unwrap(),
            "root below installed" => std::fs::write(&root, br#"{"schema_version":1,"measured_peak_bytes":50}"#).unwrap(),
            "root with per-asset" => std::fs::write(&root, br#"{"schema_version":1,"measured_peak_bytes":7}"#).unwrap(),
            _ => {}
        }
        if assets {
            for (asset, peak) in [("prefill.onnx", 1000), ("decode.onnx", 2000)] {
                std::fs::write(dir.path().join(asset), b"step").unwrap();
                std::fs::write(dir.path().join(format!("{asset}.export-receipt.json")),
                    format!(r#"{{"schema_version":1,"measured_peak_bytes":{peak}}}"#)).unwrap();
            }
        }
        match case {
            "unparsable" => std::fs::write(&root, b"not json").unwrap(),
            "no peak" => std::fs::write(&root, br#"{"schema_version":1}"#).unwrap(),
            "oversized" => std::fs::write(&root, vec![b'x'; usize::try_from(MAXIMUM_BYTES).unwrap() + 1]).unwrap(),
            "directory" => std::fs::create_dir(&root).unwrap(),
            #[cfg(unix)]
            "unreadable" => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::write(&root, br#"{"schema_version":1,"measured_peak_bytes":500}"#).unwrap();
                std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            #[cfg(unix)]
            "symlink" => {
                let target = dir.path().join("target.json");
                std::fs::write(&target, br#"{"schema_version":1,"measured_peak_bytes":500}"#).unwrap();
                std::os::unix::fs::symlink(target, &root).unwrap();
            }
            _ => {}
        }
        let result = lora_base_root_peak(dir.path());
        #[cfg(unix)]
        if case == "unreadable" {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        if let Some(charge) = expected_charge {
            let peak = result.unwrap_or_else(|error| panic!("{case}: {error:?}"));
            assert_eq!(peak, expected_peak, "{case}");
            assert_eq!(lora_base_charge(peak, Some(&installed)), charge, "{case}");
        } else {
            assert!(matches!(result, Err(ModelPackageReceiptError::Tampered(_))), "{case}: {result:?}");
        }
    }
}
