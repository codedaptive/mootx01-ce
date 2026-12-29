// codechi:test rit
//! `upgrade --backfill-only` over a registered estate with no database file, then
//! the first open: the declared posture decides plaintext or ciphertext.

use std::path::Path;

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateManifestEncryption;

use super::estate_setup::{declare, encrypted_estate, estate_record, plaintext_estate, remove_database_files};
use super::scratch::{backup_folder, backup_records, run, snapshot, stderr_of, stdout_of, Scratch, ESTATE, ESTATE_DATABASE};

/// Prepared registered upgrade plus first open, not install completion. The
/// subprocesses exercise production file custody; no Keychain or harness key
/// override is used.
fn upgrade_absent_first_open(plaintext: bool, remove_custody: bool) {
    let scratch = Scratch::new();
    if plaintext { plaintext_estate(&scratch, false); } else { encrypted_estate(&scratch); }
    let database = scratch.estate_dir().join(ESTATE_DATABASE);
    let record = estate_record(&scratch);
    remove_database_files(&scratch);
    // Gate (b): the plaintext declaration is the explicit 1.19 bytes that `install
    // --no-encrypt` writes. Upgrade must leave those bytes unchanged.
    if plaintext {
        declare(&scratch, EstateFormatVersion::V1_19, EstateManifestEncryption::Plaintext);
    }
    let declared_bytes = plaintext.then(|| std::fs::read(record.manifest_path()).expect("setup: read the declaration"));
    if remove_custody {
        std::fs::remove_file(scratch.key_path()).unwrap();
        std::fs::remove_dir_all(backup_folder(&scratch)).unwrap();
        std::fs::remove_file(record.manifest_path()).unwrap();
        assert!(!record.manifest_path().exists());
        assert!(!scratch.key_path().exists());
        assert!(!backup_folder(&scratch).exists());
        assert!(!database.exists());
    }
    let executable = Path::new(env!("CARGO_BIN_EXE_mootx01"));
    let models = moot_product_identity::installed_share::share_dir(executable).join("models.json");
    assert!(!models.exists(), "fixture must not fetch models: {}", models.display());
    let before_upgrade = snapshot(&scratch.root);
    let upgrade = run(&scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(upgrade.status.success(), "{}\n{}", stdout_of(&upgrade), stderr_of(&upgrade));
    assert!(stdout_of(&upgrade).contains("model packages: no models manifest"));
    assert!(!scratch.default_estate_dir().exists(), "estate-only upgrade must not install a default estate");
    assert!(!scratch.home.join(".local/bin/mootx01").exists(), "no installed binary");
    assert!(!database.exists(), "upgrade prepares the manifest, not the database");
    if let Some(bytes) = &declared_bytes {
        assert_eq!(
            &std::fs::read(record.manifest_path()).expect("the declaration still reads"),
            bytes,
            "upgrade does not rewrite a 1.19 plaintext declaration"
        );
    }
    let key_before_open = scratch.key_path().is_file();
    if plaintext {
        assert!(!scratch.key_path().exists());
        assert!(!backup_folder(&scratch).exists());
    }
    let posture = genius_locus_kit::EstateCatalog::read_manifest(&record).unwrap().encryption;
    if remove_custody {
        assert!(key_before_open, "upgrade must mint the key before writing the encrypted manifest");
        assert!(backup_records(&scratch) > 0, "the minted key has a scratch HOME backup record");
        assert_eq!(posture, genius_locus_kit::EstateManifestEncryption::Encrypted);
    }
    // For fixtures retaining a declaration, check first-open bytes before the
    // posture assertion so a pre-fix failure identifies actual plaintext storage.
    let opened = run(&scratch, &["preference", "list", "--db", ESTATE]);
    assert!(opened.status.success(), "{}\n{}", stdout_of(&opened), stderr_of(&opened));
    let bytes = std::fs::read(&database).unwrap();
    assert!(bytes.len() >= 16);
    assert_eq!(&bytes[..16] == b"SQLite format 3\0", plaintext, "first open must respect the encrypted default");
    if !plaintext {
        assert!(key_before_open, "upgrade must provide key before first open");
        assert!(backup_records(&scratch) > 0, "production file custody records a backup");
    }
    assert_eq!(posture, if plaintext { genius_locus_kit::EstateManifestEncryption::Plaintext }
        else { genius_locus_kit::EstateManifestEncryption::Encrypted });
    assert_eq!(genius_locus_kit::EstateCatalog::read_manifest(&record).unwrap().encryption, posture,
        "first open must not change the declared posture");
    assert_ne!(snapshot(&scratch.root), before_upgrade);
    assert!(!models.exists());
}

/// Real binary/file-custody round trip.
#[test]
fn upgrade_absent_encrypted_first_open_keeps_ciphertext() {
    upgrade_absent_first_open(false, false);
}

/// Remove the manifest with the key and backup: owner custody deliberately refuses
/// minting beside an encrypted manifest. The registered record remains, so real
/// upgrade must provide a key before its first encrypted manifest write.
#[test]
fn upgrade_absent_without_manifest_or_custody_mints_before_first_open() {
    upgrade_absent_first_open(false, true);
}

/// Gate (b), the `install --no-encrypt` outcome: a registered plaintext estate
/// declared at explicit 1.19 bytes, with no database file. Upgrade leaves the bytes
/// unchanged and the first open stays plaintext. Regression guard for the repair.
/// Real binary/file-custody round trip.
#[test]
fn upgrade_absent_plaintext_declaration_stays_plaintext() {
    upgrade_absent_first_open(true, false);
}
