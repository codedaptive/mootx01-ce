// codechi:test rit
use crate::estate_catalog::EstateManifestEncryption;
use persistence_kit::INSTALL_KEY_FILE;
use super::{EstateOpenPosture, EstateOpenPostureError};
use super::test_support::{backup_records, scratch, scratch_backup};

#[test]
fn resolve_file_refuses_a_contradictory_declaration() {
    use EstateManifestEncryption::{Off, Plaintext};
    let mut failures = Vec::new();
    for (name, registered, declared, word) in [
        ("registered plaintext", true, Plaintext, "plaintext"),
        ("registered off", true, Off, "off"),
        ("transient plaintext", false, Plaintext, "plaintext"),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let database = dir.join("estate.sqlite");
            std::fs::write(&database, [0xa7; 4096]).unwrap();
            let backup = scratch_backup(&dir);
            let result = EstateOpenPosture::resolve_file(&database, registered, Some(declared), Some(&backup));
            let error = result.unwrap_err();
            assert!(matches!(&error, EstateOpenPostureError::DeclarationContradictsEncryptedFile { database: db, declared: value } if db == &database && *value == declared), "{name}: {error:?}");
            assert_eq!(error.to_string(), format!("the estate file at {} is encrypted, but its manifest declares {word}. Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest.", database.display()));
            assert!(!dir.join(INSTALL_KEY_FILE).exists());
            assert_eq!(backup_records(&dir), 0);
            assert!(!dir.join("estate.json").exists());
            assert_eq!(std::fs::read(&database).unwrap(), vec![0xa7; 4096]);
        }).is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
