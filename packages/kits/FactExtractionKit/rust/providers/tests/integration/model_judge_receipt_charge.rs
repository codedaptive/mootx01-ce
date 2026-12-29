use crate::onnx_judge_fixture::{judge_package, SELECTOR};
use fact_extraction_kit_providers::fact_judge_runtime::descriptor;
use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::export_receipt::MAXIMUM_BYTES;
use model_runtime_kit::RuntimeFailure;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

fn with_receipt(dir: &Path, receipt: &str) {
    std::fs::write(dir.join("export-receipt.json"), receipt).unwrap();
    let path = dir.join("judge_manifest.json");
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    manifest["files_sha256"]["export-receipt.json"] = json!(format!("{:x}", Sha256::digest(receipt.as_bytes())));
    std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
}

fn fifo_receipt(dir: &Path) {
    std::fs::remove_file(dir.join("export-receipt.json")).unwrap();
    let path = std::ffi::CString::new(dir.join("export-receipt.json").into_os_string().into_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o644) }, 0);
}

#[test]
fn a_model_judge_is_charged_its_receipt_peak_or_its_installed_bytes() {
    let oversized = " ".repeat(usize::try_from(MAXIMUM_BYTES).unwrap() + 1);
    let unchanged: fn(&Path) = |_| {};
    let symlinked: fn(&Path) = |dir| {
        let target = dir.join("receipt-target.json");
        std::fs::rename(dir.join("export-receipt.json"), &target).unwrap();
        std::os::unix::fs::symlink(&target, dir.join("export-receipt.json")).unwrap();
    };
    type Row<'a> = (&'a str, Option<&'a str>, fn(&Path), Result<Option<i64>, RuntimeFailure>);
    let rows: [Row; 17] = [
        ("no receipt", None, unchanged, Ok(None)),
        ("pinned receipt absent", Some(r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#),
            |dir| std::fs::remove_file(dir.join("export-receipt.json")).unwrap(), Ok(None)),
        ("no peak", Some(r#"{"schema_version":1}"#), unchanged, Ok(None)),
        ("peak above installed", Some(r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#), unchanged, Ok(Some(1_000_000_000))),
        ("peak below installed", Some(r#"{"schema_version":1,"measured_peak_bytes":1}"#), unchanged, Ok(None)),
        ("does not parse", Some("not json"), unchanged, Ok(None)),
        ("other schema", Some(r#"{"schema_version":2,"measured_peak_bytes":1000000000}"#), unchanged, Ok(None)),
        ("symlinked", Some(r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#), symlinked, Err(RuntimeFailure::UnsupportedPackage)),
        ("oversized", Some(&oversized), unchanged, Err(RuntimeFailure::UnsupportedPackage)),
        ("pin differs", Some(r#"{"schema_version":1}"#), |dir| std::fs::write(dir.join("export-receipt.json"), "{}").unwrap(),
            Err(RuntimeFailure::AssetMismatch)),
        ("unreadable", Some(r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#), |dir| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.join("export-receipt.json"), std::fs::Permissions::from_mode(0o000)).unwrap();
        }, Ok(None)),
        ("unpinned with peak", None,
            |dir| std::fs::write(dir.join("export-receipt.json"), r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#).unwrap(),
            Ok(Some(1_000_000_000))),
        ("unpinned unparsable", None, |dir| std::fs::write(dir.join("export-receipt.json"), "not json").unwrap(), Ok(None)),
        ("directory at path", Some("{}"), |dir| {
            std::fs::remove_file(dir.join("export-receipt.json")).unwrap();
            std::fs::create_dir(dir.join("export-receipt.json")).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage)),
        ("fifo at path", Some("{}"), fifo_receipt, Err(RuntimeFailure::UnsupportedPackage)),
        ("dangling receipt link", Some("{}"), |dir| {
            std::fs::remove_file(dir.join("export-receipt.json")).unwrap();
            std::os::unix::fs::symlink(dir.join("missing"), dir.join("export-receipt.json")).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage)),
        ("dangling model link", None, |dir| {
            std::fs::remove_file(dir.join("model.onnx")).unwrap();
            std::os::unix::fs::symlink(dir.join("missing"), dir.join("model.onnx")).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage)),
    ];
    for (case, receipt, edit, expected) in rows {
        let dir = judge_package("ok");
        if let Some(receipt) = receipt {
            with_receipt(dir.path(), receipt);
        }
        let package = FactJudgePackage::load(dir.path(), SELECTOR).unwrap_or_else(|error| panic!("{case}: {error:?}"));
        edit(dir.path());
        let built = descriptor(&package);
        if case == "unreadable" {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.path().join("export-receipt.json"), std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        match expected {
            Ok(peak) => {
                let d = built.unwrap_or_else(|error| panic!("{case}: {error:?}"));
                assert_eq!(d.estimated_peak_bytes, peak.unwrap_or(d.installed_bytes), "{case}");
            }
            Err(failure) => assert_eq!(built.err(), Some(failure), "{case}"),
        }
    }
}

#[test]
fn a_model_judge_with_a_receipt_present_at_load_is_charged_its_receipt_peak() {
    use std::os::unix::fs::PermissionsExt;
    let peak = r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#;
    let oversized = " ".repeat(usize::try_from(MAXIMUM_BYTES).unwrap() + 1);
    type Row<'a> = (&'a str, &'a str, bool, Result<Option<i64>, RuntimeFailure>, bool);
    let rows: [Row; 9] = [
        ("unreadable", peak, true, Ok(None), true),
        ("unpinned unreadable", peak, false, Ok(None), false),
        ("directory", peak, true, Err(RuntimeFailure::UnsupportedPackage), false),
        ("fifo", peak, true, Err(RuntimeFailure::UnsupportedPackage), false),
        ("symlinked", peak, true, Err(RuntimeFailure::UnsupportedPackage), false),
        ("dangling receipt link", peak, true, Err(RuntimeFailure::UnsupportedPackage), false),
        ("unpinned with a peak", peak, false, Ok(Some(1_000_000_000)), true),
        ("unpinned unparsable", "not json", false, Ok(None), true),
        ("unpinned oversized", &oversized, false, Err(RuntimeFailure::UnsupportedPackage), false),
    ];
    for (case, receipt, pinned, expected, has_asset) in rows {
        {
            let dir = judge_package("ok");
            let target = tempfile::tempdir().unwrap();
            if pinned { with_receipt(dir.path(), receipt); }
            else { std::fs::write(dir.path().join("export-receipt.json"), receipt).unwrap(); }
            let path = dir.path().join("export-receipt.json");
            match case {
                "unreadable" | "unpinned unreadable" =>
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap(),
                "directory" => { std::fs::remove_file(&path).unwrap(); std::fs::create_dir(&path).unwrap(); }
                "fifo" => fifo_receipt(dir.path()),
                "symlinked" => {
                    std::fs::copy(&path, target.path().join("copy")).unwrap();
                    std::fs::remove_file(&path).unwrap();
                    std::os::unix::fs::symlink(target.path().join("copy"), &path).unwrap();
                }
                "dangling receipt link" => {
                    std::fs::remove_file(&path).unwrap();
                    std::os::unix::fs::symlink(target.path().join("missing"), &path).unwrap();
                }
                _ => {}
            }
            let loaded = FactJudgePackage::load(dir.path(), SELECTOR);
            let built = loaded.as_ref().ok().map(descriptor);
            if case == "unreadable" || case == "unpinned unreadable" {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            }
            assert!(loaded.is_ok(), "{case}: load failed: {:?}", loaded.err());
            let built = built.unwrap();
            match expected {
                Ok(peak) => {
                    let d = built.unwrap_or_else(|error| panic!("{case}: {error:?}"));
                    assert_eq!(d.estimated_peak_bytes, peak.unwrap_or(d.installed_bytes), "{case}");
                    let asset = d.assets.iter().find(|asset| asset.name == "judge/export-receipt.json");
                    assert_eq!(asset.is_some(), has_asset, "{case}: receipt asset");
                    if let Some(asset) = asset {
                        assert_eq!(asset.sha256, format!("{:x}", Sha256::digest(receipt.as_bytes())), "{case}: receipt hash");
                    }
                }
                Err(failure) => assert_eq!(built.err(), Some(failure), "{case}"),
            }
        }
    }
}
