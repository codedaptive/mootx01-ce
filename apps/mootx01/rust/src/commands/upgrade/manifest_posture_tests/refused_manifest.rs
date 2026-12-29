// codechi:test rit
use super::*;

#[test]
fn refused_manifest_fails_before_key_provision() {
    let scratch = crate::test_support::ScratchDir::new("refused-manifest-before-key");
    let mut failures = Vec::new();
    for (word, encryption) in [
        ("encrypted", EstateManifestEncryption::Encrypted),
        ("off", EstateManifestEncryption::Off),
    ] {
        for (file_state, contents) in [
            ("absent", None),
            ("empty", Some(b"" as &[u8])),
            ("plaintext", Some(b"SQLite format 3\0" as &[u8])),
            ("ciphertext", Some(b"ciphertext fixture" as &[u8])),
        ] {
            let name = format!("{file_state}-{word}");
            let record = registered_sqlite(&scratch, &name);
            declare(&record, EstateFormatVersion::CURRENT, encryption);
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&std::fs::read(record.manifest_path()).unwrap()).unwrap();
            manifest["unexpected"] = serde_json::json!("unknown");
            let before = serde_json::to_vec(&manifest).unwrap();
            std::fs::write(record.manifest_path(), &before).unwrap();
            if let Some(contents) = contents {
                std::fs::write(record.database_path(), contents).unwrap();
            }
            let calls = std::cell::Cell::new(0);
            let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
                calls.set(calls.get() + 1);
                Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join(format!("backup-{name}"))))
            });
            let mut row = Vec::new();
            let expected = format!(
                "estate manifest at {} is unreadable: unknown keys [\"unexpected\"]; a manifest may not carry paths or redirects",
                record.manifest_path().display(),
            );
            let rendered = result.map_err(|error| error.to_string());
            if rendered != Err(expected.clone()) {
                row.push(format!("expected Err({expected:?}), got {rendered:?}"));
            }
            if calls.get() != 0 { row.push("backup was resolved".into()); }
            if std::fs::read(record.manifest_path()).unwrap() != before { row.push("manifest changed".into()); }
            if record.directory.join("db.key").exists() { row.push("db.key was created".into()); }
            if row.is_empty() {
                eprintln!("{name}: passed");
            } else {
                failures.push(format!("{name}: {}", row.join(", ")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
