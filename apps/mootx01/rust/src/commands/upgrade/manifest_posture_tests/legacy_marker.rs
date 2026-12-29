// codechi:test rit
use super::*;

#[test]
fn retire_legacy_encryption_opt_out() {
    let scratch = crate::test_support::ScratchDir::new("legacy-marker");
    let mut failures = Vec::new();
    for name in [
        "off", "no-manifest", "refused", "pending", "transient", "ciphertext",
        "short-no-manifest", "ciphertext-plaintext",
    ] {
        let mut record = registered_sqlite(&scratch, name);
        let marker = record.legacy_encryption_opt_out_path();
        std::fs::write(&marker, b"").unwrap();
        match name {
            "ciphertext" => {
                declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted);
                std::fs::write(record.database_path(), b"ciphertext fixture").unwrap();
            }
            "short-no-manifest" => std::fs::write(record.database_path(), b"SQLi").unwrap(),
            "ciphertext-plaintext" => {
                declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Plaintext);
                std::fs::write(record.database_path(), b"ciphertext fixture").unwrap();
            }
            "pending" => {
                std::fs::write(record.database_path(), b"SQLite format 3\0 and a body").unwrap();
                std::fs::write(record.directory.join(persistence_kit::INSTALL_KEY_FILE), [42u8; 32]).unwrap();
            }
            "transient" => {
                record.kind = EstateRecordKind::Transient;
                declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted);
            }
            "no-manifest" => {}
            _ => declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Off),
        }
        if name == "refused" {
            let mut manifest: serde_json::Value =
                serde_json::from_slice(&std::fs::read(record.manifest_path()).unwrap()).unwrap();
            manifest["unexpected"] = serde_json::json!("unknown");
            std::fs::write(record.manifest_path(), serde_json::to_vec(&manifest).unwrap()).unwrap();
        }
        let before = std::fs::read(record.manifest_path()).ok();
        let result = super::super::retire_legacy_encryption_opt_out(&record, &mint_schema_upgrade_admission(), 1_700_000_000_456);
        let mut row = Vec::new();
        let expected_result = match name {
            "transient" => matches!(&result, Err(StepCause::Refused(StepRefusal::PostureRefused(
                genius_locus_kit::EstatePostureMismatch::EncryptedDeclaredOnTransientEstate)))),
            "refused" => result.is_err(),
            _ => result.is_ok(),
        };
        if !expected_result { row.push(format!("unexpected result: {result:?}")); }
        if marker.exists() != matches!(name,
            "refused" | "pending" | "transient" | "short-no-manifest" | "ciphertext-plaintext"
        ) {
            row.push("wrong marker state".into());
        }
        if name != "no-manifest" && std::fs::read(record.manifest_path()).ok() != before {
            row.push("manifest bytes changed".into());
        }
        if matches!(name, "off" | "no-manifest" | "ciphertext") {
            let expected = match name {
                "off" => EstateManifestEncryption::Off,
                "ciphertext" => EstateManifestEncryption::Encrypted,
                _ => EstateManifestEncryption::Plaintext,
            };
            let actual = manifest_refresh::declared_encryption(&record).unwrap();
            if actual != Some(expected) { row.push(format!("expected {expected:?}, got {actual:?}")); }
        }
        if row.is_empty() { eprintln!("{name}: passed"); }
        else { failures.push(format!("{name}: {}", row.join(", "))); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
