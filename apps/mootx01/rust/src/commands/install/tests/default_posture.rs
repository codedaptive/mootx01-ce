// codechi:test rit
use super::super::*;
use crate::test_support::ScratchDir;
use genius_locus_kit::{EstateBackend, EstateManifestEncryption, EstateRecord, EstateRecordKind};
use genius_locus_kit::estate_format::EstateFormatVersion;

#[test]
fn default_estate_posture_keeps_off_and_refuses_a_refused_manifest() {
    let scratch = ScratchDir::new("install-default-posture");
    let format = EstateFormatVersion::CURRENT;
    let cases = [
        ("absent-off", false, "off"),
        ("empty-off", true, "off"),
        ("absent-refused", false, "refused"),
        ("empty-refused", true, "refused"),
        ("absent-none", false, "none"),
    ];
    let mut failures = Vec::new();
    for (name, empty, declaration) in cases {
        let record = EstateRecord::with(name, scratch.join(name), EstateRecordKind::Registered, EstateBackend::Sqlite);
        std::fs::create_dir_all(&record.directory).unwrap();
        if empty {
            std::fs::write(record.database_path(), b"").unwrap();
        }
        if declaration != "none" {
            manifest_refresh::refresh_current_manifest(&record, None, EstateManifestEncryption::Off, None, 1).unwrap();
        }
        if declaration == "refused" {
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&std::fs::read(record.manifest_path()).unwrap()).unwrap();
            manifest["unexpected"] = serde_json::json!("unknown");
            std::fs::write(record.manifest_path(), serde_json::to_vec(&manifest).unwrap()).unwrap();
        }
        let before = std::fs::read(record.manifest_path()).ok();
        let calls = std::cell::Cell::new(0);
        let result = default_estate_posture(&record, format, || {
            calls.set(calls.get() + 1);
            Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join(format!("backup-{name}"))))
        }, 1_700_000_000_123);
        let mut row = Vec::new();
        match declaration {
            "off" => {
                let expected = Ok(Some("Estate encryption: OFF (recorded in estate.json); the new estate will be created UNENCRYPTED.".to_string()));
                if result != expected { row.push(format!("expected {expected:?}, got {result:?}")); }
            }
            "refused" => match &result {
                Err(error) if error.starts_with("mootx01: ")
                    && error.contains("unknown keys [\"unexpected\"]; a manifest may not carry paths or redirects") => {}
                _ => row.push(format!("expected manifest refusal, got {result:?}")),
            },
            _ => if result != Ok(None) { row.push(format!("expected Ok(None), got {result:?}")); },
        }
        if std::fs::read(record.manifest_path()).ok() != before { row.push("manifest changed".into()); }
        if calls.get() != 0 { row.push("backup was resolved".into()); }
        if record.directory.join("db.key").exists() { row.push("db.key was created".into()); }
        if row.is_empty() {
            eprintln!("{name}: passed");
        } else {
            failures.push(format!("{name}: {}", row.join(", ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
