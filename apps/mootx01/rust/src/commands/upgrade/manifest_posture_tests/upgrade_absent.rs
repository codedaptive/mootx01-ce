// codechi:test rit
use super::*;

#[test]
fn upgrade_absent_registered_estate_gets_key_before_manifest() {
    let scratch = crate::test_support::ScratchDir::new("upgrade-absent-key");
    let record = EstateRecord::with("work", scratch.join("work"),
        EstateRecordKind::Registered, genius_locus_kit::EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
        assert!(!record.manifest_path().exists(), "key resolution precedes the manifest write");
        Ok(backup)
    }).unwrap();
    assert!(record.directory.join("db.key").is_file());
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Encrypted);
}

#[test]
fn upgrade_absent_failed_provision_leaves_manifest_untouched() {
    let scratch = crate::test_support::ScratchDir::new("upgrade-absent-refusal");
    let record = EstateRecord::with("work", scratch.join("work"),
        EstateRecordKind::Registered, genius_locus_kit::EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    let blocker = scratch.join("blocker");
    std::fs::write(&blocker, b"not a directory").unwrap();
    let backup = persistence_kit::InstallKeyBackup::Directory(blocker);
    let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || Ok(backup));
    assert!(result.is_ok(), "a failed provision does not fail the step (S-193 item 3): {result:?}");
    assert!(!record.directory.join("db.key").exists());
    assert!(!record.manifest_path().exists(), "failed provision must not write a manifest");
}

#[test]
fn upgrade_absent_failed_provision_preserves_existing_encrypted_manifest_bytes() {
    let scratch = crate::test_support::ScratchDir::new("upgrade-absent-existing-manifest-refusal");
    let record = EstateRecord::with("work", scratch.join("work"),
        EstateRecordKind::Registered, genius_locus_kit::EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted);
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Encrypted);
    let manifest_before = std::fs::read(record.manifest_path()).unwrap();
    assert!(!record.database_path().exists(), "the registered SQLite estate is absent");
    let blocker = scratch.join("blocker");
    std::fs::write(&blocker, b"not a directory").unwrap();
    let backup = persistence_kit::InstallKeyBackup::Directory(blocker);
    let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || Ok(backup));
    assert!(result.is_ok(), "a failed provision does not fail the step (S-193 item 3): {result:?}");
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_before,
        "failed provision must leave the existing manifest byte-for-byte unchanged");
    assert!(!record.directory.join("db.key").exists(), "no key file was made");
}

#[test]
fn upgrade_absent_inside_install_tree_refuses() {
    let scratch = crate::test_support::ScratchDir::new("upgrade-absent-inside-tree");
    std::fs::create_dir_all(&*scratch).unwrap();
    let root = std::fs::canonicalize(&*scratch).unwrap();
    let home = root.join("home");
    let _home = crate::test_support::InstallTreeHomeOverride::set(&home);
    let mut failures = Vec::new();
    for (name, contents) in [("absent", None), ("empty", Some(b"" as &[u8]))] {
        let directory = home.join(format!(".mootx01/estates/{name}"));
        let record = EstateRecord::with(name, directory.clone(),
            EstateRecordKind::Registered, genius_locus_kit::EstateBackend::Sqlite);
        std::fs::create_dir_all(&directory).unwrap();
        declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
        if let Some(contents) = contents {
            std::fs::write(record.database_path(), contents).unwrap();
        }
        let before = std::fs::read(record.manifest_path()).unwrap();
        let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed,
            || panic!("no backup is resolved for an estate inside the install tree: {name}"));
        let expected = format!(
            "refused: {} is inside {}, which uninstall removes; choose a path outside it",
            directory.display(), home.join(".mootx01").display());
        let rendered = result.map_err(|e| e.to_string());
        if rendered != Err(expected.clone()) {
            failures.push(format!("{name}: expected Err({expected:?}), got {rendered:?}"));
        }
        if std::fs::read(record.manifest_path()).unwrap() != before {
            failures.push(format!("{name}: the manifest changed"));
        }
        if directory.join("db.key").exists() {
            failures.push(format!("{name}: a db.key was made"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn upgrade_absent_non_sqlite_never_resolves_a_key() {
    let scratch = crate::test_support::ScratchDir::new("upgrade-absent-pg");
    let cases: [(&str, Option<&[u8]>, EstateManifestEncryption); 4] = [
        ("absent", None, EstateManifestEncryption::Plaintext),
        ("empty", Some(b""), EstateManifestEncryption::Encrypted),
        ("ciphertext", Some(&[0xA5; 32]), EstateManifestEncryption::Encrypted),
        ("plaintext", Some(b"SQLite format 3\0"), EstateManifestEncryption::Plaintext),
    ];
    for (name, contents, default_posture) in cases {
        for declares_plaintext in [false, true] {
            let directory = scratch.join(format!("{name}-{declares_plaintext}"));
            let record = EstateRecord::with(name, directory,
                EstateRecordKind::Registered,
                genius_locus_kit::EstateBackend::Postgresql { connection_string: "not a connection string".into() });
            std::fs::create_dir_all(&record.directory).unwrap();
            if let Some(contents) = contents {
                std::fs::write(record.database_path(), contents).unwrap();
            }
            if declares_plaintext {
                declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Plaintext);
            }
            let backup = record.directory.join("backup");
            refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
                std::fs::create_dir_all(&backup).unwrap();
                panic!("non-file backend must not resolve backup custody: {name}, plaintext declaration={declares_plaintext}")
            }).unwrap();
            assert!(!record.directory.join("db.key").exists(), "{name}, plaintext declaration={declares_plaintext}");
            assert!(!backup.exists(), "{name}, plaintext declaration={declares_plaintext}");
            let expected = if name == "empty" && declares_plaintext {
                EstateManifestEncryption::Plaintext
            } else {
                default_posture
            };
            assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption,
                expected, "{name}, plaintext declaration={declares_plaintext}");
        }
    }
}
