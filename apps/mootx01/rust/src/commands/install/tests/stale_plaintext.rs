// codechi:test rit
use super::super::*;
use super::support::*;
use crate::test_support::ScratchDir;
use genius_locus_kit::EstateCatalog;

#[test]
fn stale_plaintext_declaration_gets_its_key_before_the_encrypted_manifest() {
    use genius_locus_kit::EstateManifestEncryption;
    let scratch = ScratchDir::new("mootx01-install-stale-key");
    let record = absent_stale_plaintext_estate(&scratch, "stale-key");
    let _catalog = register_for_clear(&scratch, &record);
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    let format = genius_locus_kit::estate_format::EstateFormatVersion::CURRENT;
    replace_stale_plaintext_declaration(&record, format, || Ok(backup), 2).unwrap();
    assert!(record.directory.join("db.key").is_file(), "the key is provided beside the estate");
    assert_eq!(
        EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Encrypted
    );
}

#[test]
fn a_failed_key_provision_refuses_the_encrypted_manifest_write() {
    let scratch = ScratchDir::new("mootx01-install-stale-refused");
    let record = stale_plaintext_estate(&scratch, "stale-refused");
    let _catalog = register_for_clear(&scratch, &record);
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    let format = genius_locus_kit::estate_format::EstateFormatVersion::CURRENT;
    let manifest_before = std::fs::read(record.manifest_path()).unwrap();
    let result = replace_stale_plaintext_declaration(&record, format, || Ok(backup), 2);
    assert!(result.is_err(), "a failed key provision is reported, not swallowed");
    let error = result.unwrap_err();
    assert!(matches!(&error, StalePlaintextDeclarationError::KeyProvisionFailed(_)));
    let StalePlaintextDeclarationError::KeyProvisionFailed(detail) = &error else {
        panic!("a failed key provision is KeyProvisionFailed");
    };
    assert!(detail.contains("declares plaintext"), "{detail}");
    assert_eq!(error.recovery_guidance(), ". Pass --no-encrypt if plaintext was intended.");
    assert!(
        !format!("{error}{}", error.recovery_guidance()).contains(".."),
        "the refusal never doubles a period: {error}"
    );
    assert!(!record.directory.join("db.key").exists(), "no key file was made");
    assert_eq!(
        std::fs::read(record.manifest_path()).unwrap(),
        manifest_before,
        "the plaintext declaration is untouched when the key was not provided"
    );
}

/// A key-provision refusal whose detail has no final period gets the guidance's
/// own period.
#[test]
fn key_provision_guidance_adds_a_period_after_a_detail_without_a_period() {
    let error = StalePlaintextDeclarationError::KeyProvisionFailed("the key backup folder is not a folder".to_string());
    assert_eq!(
        error.recovery_guidance(),
        ". Pass --no-encrypt if plaintext was intended."
    );
    assert_eq!(
        format!("{error}{}", error.recovery_guidance()),
        "the key backup folder is not a folder. Pass --no-encrypt if plaintext was intended."
    );
}

/// A key-provision refusal whose detail already ends in a period gets no second
/// period: the guidance opens with a space, not another full stop.
#[test]
fn key_provision_guidance_adds_no_second_period_after_a_detail_with_a_period() {
    let error = StalePlaintextDeclarationError::KeyProvisionFailed("the key backup folder is not a folder.".to_string());
    assert_eq!(
        error.recovery_guidance(),
        " Pass --no-encrypt if plaintext was intended."
    );
    let rendered = format!("{error}{}", error.recovery_guidance());
    assert_eq!(
        rendered,
        "the key backup folder is not a folder. Pass --no-encrypt if plaintext was intended."
    );
    assert!(!rendered.contains(".."), "no double period: {rendered}");
}

#[test]
fn an_absent_estates_stale_declaration_is_removed_before_its_key_is_provided() {
    use genius_locus_kit::EstateManifestEncryption;
    let scratch = ScratchDir::new("mootx01-install-stale-absent");
    std::fs::create_dir_all(&*scratch).unwrap();
    for (name, empty) in [("stale-absent", false), ("zero-length", true)] {
        let record = absent_stale_plaintext_estate(&scratch, name);
        let _catalog = register_for_clear(&scratch, &record);
        let encrypted = encrypted_manifest_of(&record);
        if empty {
            std::fs::write(record.manifest_path(), b"").unwrap();
        }
        let assert_cleared = || {
            if empty {
                assert!(std::fs::read(record.manifest_path()).unwrap().is_empty());
            } else {
                assert!(!record.manifest_path().exists(), "{name}: the stale manifest must be absent");
            }
        };
        let mut provisions = 0;
        let mut refreshed = false;
        replace_stale_plaintext_declaration_with_refresh(
            &record,
            |target| {
                let cleared = clear_declaration(target)?;
                assert_eq!(cleared, !empty, "{name}");
                Ok(cleared)
            },
            || {
                provisions += 1;
                if EstateCatalog::read_manifest(&record).is_ok_and(|m| m.encryption == EstateManifestEncryption::Plaintext) {
                    return Err("estate.json declares plaintext: no key is made for it".to_string());
                }
                assert_cleared();
                Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join("backup")))
            },
            || {
                assert!(record.directory.join("db.key").is_file(), "{name}: the key precedes refresh");
                assert_cleared();
                refreshed = true;
                EstateCatalog::write_manifest(&encrypted, &record).map_err(|e| e.to_string())
            },
        )
        .unwrap();

        assert_eq!(provisions, 1, "{name}");
        assert!(refreshed, "{name}");
        assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Encrypted, "{name}");
    }
}

#[test]
fn install_clears_before_key_and_writes_nothing_while_pending() {
    let scratch = ScratchDir::new("install-pending");
    let record = stale_plaintext_estate(&scratch, "pending");
    let _catalog = register_for_clear(&scratch, &record);
    std::fs::write(record.database_path(), b"SQLite format 3\0").unwrap();
    replace_stale_plaintext_declaration_with_refresh(&record, clear_declaration, || {
        assert!(!record.manifest_path().exists());
        Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join("backup")))
    }, || panic!("pending must not write a manifest")).unwrap();
    assert!(record.directory.join("db.key").is_file());
    assert!(!record.manifest_path().exists());
}

#[test]
fn a_failed_declaration_removal_provides_no_key() {
    let scratch = ScratchDir::new("mootx01-install-stale-removal-refused");
    let record = absent_stale_plaintext_estate(&scratch, "stale-removal-refused");
    let manifest_before = std::fs::read(record.manifest_path()).unwrap();

    let error = replace_stale_plaintext_declaration_with_refresh(
        &record,
        |_| Err(StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey("forced removal failure".into())),
        || panic!("no key is provided after a failed removal"),
        || panic!("no manifest is written after a failed removal"),
    )
    .unwrap_err();

    assert_eq!(error, StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey("forced removal failure".to_string()));
    assert!(!record.directory.join("db.key").exists());
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_before);
}

#[test]
fn a_ciphertext_declaration_removal_refusal_provides_no_key() {
    use genius_locus_kit::{estate_format::EstateFormatVersion, EstatePostureMismatch};
    let scratch = ScratchDir::new("mootx01-install-stale-ciphertext-refused");
    let record = stale_plaintext_estate(&scratch, "stale-ciphertext-refused");
    let _catalog = register_for_clear(&scratch, &record);
    std::fs::write(record.database_path(), [0xA7; 4096]).unwrap();
    let manifest_before = std::fs::read(record.manifest_path()).unwrap();

    let result = replace_stale_plaintext_declaration(
        &record,
        EstateFormatVersion::CURRENT,
        || panic!("no key is provided after a failed removal"),
        2,
    );

    assert_eq!(result, Err(StalePlaintextDeclarationError::PostureRefused(
        EstatePostureMismatch::PlaintextDeclaredOnNonPlaintextFile,
    )));
    assert!(!record.directory.join("db.key").exists());
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_before);
}

#[test]
fn a_failed_key_provision_leaves_an_absent_estate_no_manifest() {
    let scratch = ScratchDir::new("mootx01-install-stale-absent-refused");
    let record = absent_stale_plaintext_estate(&scratch, "stale-absent-refused");
    let _catalog = register_for_clear(&scratch, &record);

    let error = replace_stale_plaintext_declaration_with_refresh(
        &record,
        clear_declaration,
        || Err("forced provision failure".to_string()),
        || panic!("no manifest is written after a failed provision"),
    )
    .unwrap_err();

    assert_eq!(error, StalePlaintextDeclarationError::KeyProvisionFailed("forced provision failure".to_string()));
    assert!(!record.manifest_path().exists());
    assert!(!record.directory.join("db.key").exists());
}

#[test]
fn a_failed_manifest_write_keeps_the_key_and_the_retry_mints_none() {
    use genius_locus_kit::EstateManifestEncryption;
    let scratch = ScratchDir::new("mootx01-install-stale-manifest-refused");
    let record = absent_stale_plaintext_estate(&scratch, "stale-manifest-refused");
    let _catalog = register_for_clear(&scratch, &record);
    let encrypted = encrypted_manifest_of(&record);
    let folder = scratch.join("backup");
    let backup = || Ok(persistence_kit::InstallKeyBackup::Directory(folder.clone()));
    let records = || -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
        std::fs::read_dir(&folder).unwrap().map(|entry| {
            let path = entry.unwrap().path();
            (path.file_name().unwrap().into(), std::fs::read(path).unwrap())
        }).collect()
    };
    let error = replace_stale_plaintext_declaration_with_refresh(&record, clear_declaration, backup, || {
        assert!(record.directory.join("db.key").is_file(), "provision precedes refresh");
        Err("forced manifest refresh failure".to_string())
    }).unwrap_err();
    let key = std::fs::read(record.directory.join("db.key")).unwrap();
    let records_before = records();
    assert_eq!(key.len(), 32, "the provided key stays after the failed write");
    assert_eq!(records_before.len(), 1, "the provided key's backup stays");
    assert!(!record.manifest_path().exists(), "the removed declaration does not come back");
    assert_eq!(error, StalePlaintextDeclarationError::ManifestWriteFailedKeyKept("forced manifest refresh failure".to_string()));
    assert_eq!(error.to_string(), "forced manifest refresh failure. The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another.");
    assert!(error.recovery_guidance().is_empty(), "a kept key needs a retry, not manual removal");

    replace_stale_plaintext_declaration_with_refresh(&record, clear_declaration, backup, || {
        EstateCatalog::write_manifest(&encrypted, &record).map_err(|e| e.to_string())
    }).unwrap();

    assert_eq!(std::fs::read(record.directory.join("db.key")).unwrap(), key, "the retry reuses the same key");
    assert_eq!(records(), records_before, "no backup entry was added, removed or rewritten");
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Encrypted);
}

/// A transient estate has no key to keep when its manifest refresh fails.
#[test]
fn a_failed_transient_manifest_write_does_not_claim_a_key_was_kept() {
    let scratch = ScratchDir::new("mootx01-install-transient-manifest-refused");
    std::fs::create_dir_all(&*scratch).unwrap();
    let mut record = stale_plaintext_estate(&scratch, "transient-manifest-refused");
    record.kind = genius_locus_kit::EstateRecordKind::Transient;
    let manifest_before = std::fs::read(record.manifest_path()).unwrap();

    let error = replace_stale_plaintext_declaration_with_refresh(
        &record,
        |_| panic!("a transient estate's manifest is never removed"),
        || panic!("a transient estate must never resolve a key backup"),
        || Err("forced transient manifest refresh failure".to_string()),
    ).unwrap_err();

    assert_eq!(error, StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey("forced transient manifest refresh failure".to_string()));
    assert_eq!(error.to_string(), "forced transient manifest refresh failure. The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries.");
    assert!(!error.to_string().contains("key was kept"));
    assert!(error.recovery_guidance().is_empty(), "a failed manifest write needs a retry");
    assert!(!record.directory.join("db.key").exists());
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_before);
}

#[test]
fn a_registered_estate_inside_the_install_tree_is_refused_and_one_outside_it_is_refreshed() {
    use genius_locus_kit::{EstateBackend, EstateCatalogError, EstateRecordKind};
    let rows: [(&str, &str, bool); 2] = [("inside the tree", ".mootx01/stale", false), ("outside the tree", "elsewhere/stale", true)];
    let mut failures = Vec::new();
    for (name, relative, allowed) in rows {
        let _lock = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let scratch = ScratchDir::new("mootx01-install-stale-tree");
        std::fs::create_dir_all(&*scratch).unwrap();
        let root = std::fs::canonicalize(&*scratch).unwrap();
        let home = root.join("home");
        std::fs::create_dir_all(&home).unwrap();
        let _home = crate::test_support::InstallTreeHomeOverride::set(&home);
        let directory = home.join(relative);
        if allowed {
            std::fs::create_dir_all(&directory).unwrap();
        }
        let record = genius_locus_kit::EstateRecord::with("stale", directory.clone(), EstateRecordKind::Registered, EstateBackend::Sqlite);
        let refreshed = std::cell::Cell::new(false);
        let result = replace_stale_plaintext_declaration_with_refresh(
            &record,
            |_| Ok(false),
            || Ok(persistence_kit::InstallKeyBackup::Directory(root.join("backup"))),
            || {
                refreshed.set(true);
                Ok(())
            },
        );
        let expected = if allowed {
            Ok(())
        } else {
            Err(StalePlaintextDeclarationError::InsideInstallTree(EstateCatalogError::InsideInstallTree {
                path: home.join(".mootx01/stale"),
                tree: home.join(".mootx01"),
            }))
        };
        if result != expected {
            failures.push(format!("{name}: expected {expected:?}, got {result:?}"));
        }
        if refreshed.get() != allowed {
            failures.push(format!("{name}: refresh ran: {}", refreshed.get()));
        }
        if std::fs::symlink_metadata(home.join(".mootx01")).is_ok() {
            failures.push(format!("{name}: something was written inside the tree"));
        }
        if root.join("backup").exists() != allowed {
            failures.push(format!("{name}: key backup present: {}", root.join("backup").exists()));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
