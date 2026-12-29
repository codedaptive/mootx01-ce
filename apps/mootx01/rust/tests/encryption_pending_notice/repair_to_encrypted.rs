// codechi:test rit
//! Repair gates (a) and (a'): a 1.18 plaintext declaration over an absent database
//! is repaired to Encrypted 1.19, and a failed key provision leaves no plaintext.

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateCatalog, EstateManifestEncryption};

use super::estate_setup::{encrypted_estate, estate_record, remove_database_files, v118_plaintext_without_database};
use super::scratch::{backup_folder, backup_records, run, stderr_of, stdout_of, Scratch, ESTATE, ESTATE_DATABASE};

/// Gate (a): a 1.18 plaintext declaration over an absent database is repaired by
/// `upgrade`. The removal succeeds, the ordinary refresh provides the key before it
/// writes an Encrypted 1.19 manifest, and the first open creates ciphertext. Upgrade
/// and open are real binary subprocesses with production file custody.
#[test]
fn upgrade_v118_plaintext_declaration_without_database_upgrades_to_encrypted() {
    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    let record = estate_record(&s);
    let upgrade = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(upgrade.status.success(), "upgrade must succeed:\n{}\n{}", stdout_of(&upgrade), stderr_of(&upgrade));
    // Port parity with Swift: a successful removal prints nothing of its own; the
    // refresh's own line follows it.
    assert!(
        !stdout_of(&upgrade).contains("removed the plaintext declaration"),
        "a successful repair prints no line of its own:\n{}",
        stdout_of(&upgrade)
    );
    let manifest = EstateCatalog::read_manifest(&record).expect("the repaired manifest reads");
    assert_eq!(manifest.encryption, EstateManifestEncryption::Encrypted, "the repaired declaration is Encrypted");
    assert_eq!(manifest.format_version, EstateFormatVersion::V1_19, "the repaired declaration is stamped 1.19");
    assert!(s.key_path().is_file(), "upgrade provides db.key before it writes the Encrypted manifest");
    assert!(backup_records(&s) > 0, "the provided key has a backup record");

    let opened = run(&s, &["preference", "list", "--db", ESTATE]);
    assert!(opened.status.success(), "first open must succeed:\n{}\n{}", stdout_of(&opened), stderr_of(&opened));
    let bytes = std::fs::read(s.estate_dir().join(ESTATE_DATABASE)).expect("the first open creates the database");
    assert!(bytes.len() >= 16, "the database holds a header");
    assert_ne!(
        &bytes[..16],
        b"SQLite format 3\0",
        "the first open creates ciphertext, not a plaintext SQLite file"
    );
    assert_eq!(
        EstateCatalog::read_manifest(&record).expect("the manifest reads after the open").encryption,
        EstateManifestEncryption::Encrypted,
        "the first open does not change the declared posture"
    );
}

/// Gate (a'): the same declaration, with the key provision forced to fail. A regular
/// file at the backup location stops the provision, which is the failure an
/// unwritable backup folder gives. The repair removes the 1.18 declaration, and the
/// ordinary refresh then refuses to write an Encrypted manifest without its key, so
/// the estate keeps no manifest, no key and no database file.
///
/// The upgrade completes: a failed key provision is not a step failure (S-193 item 3).
/// Its exit status is also compared with a control, an ordinary Encrypted 1.19 estate
/// hitting the same failed provision; S-193 item 3 makes the two the same. The first
/// open must never create a plaintext database: it either refuses with the database
/// still absent, or creates a file that is not a plaintext SQLite file.
///
/// Real binary subprocesses: the control's setup and upgrade, this estate's setup,
/// upgrade and first open.
#[test]
fn upgrade_v118_plaintext_declaration_with_failed_key_provision_leaves_no_plaintext() {
    let control = Scratch::new();
    encrypted_estate(&control);
    remove_database_files(&control);
    std::fs::remove_file(control.key_path()).expect("setup: remove the control's db.key");
    std::fs::remove_dir_all(backup_folder(&control)).expect("setup: remove the control's backup folder");
    std::fs::write(backup_folder(&control), b"a file, not a folder").expect("setup: block the control's backup");
    let control_run = run(&control, &["upgrade", "--backfill-only", "--db", ESTATE]);

    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    std::fs::write(backup_folder(&s), b"a file, not a folder").expect("setup: block the backup");
    let record = estate_record(&s);
    let upgrade = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(
        upgrade.status.success(),
        "the upgrade completes when the key provision fails:\n{}\n{}",
        stdout_of(&upgrade),
        stderr_of(&upgrade)
    );
    assert_eq!(
        upgrade.status.code(),
        control_run.status.code(),
        "a failed key provision exits as an ordinary failed provision does\n\
         repair stdout:\n{}\nrepair stderr:\n{}\ncontrol stdout:\n{}\ncontrol stderr:\n{}",
        stdout_of(&upgrade),
        stderr_of(&upgrade),
        stdout_of(&control_run),
        stderr_of(&control_run)
    );
    assert!(
        !record.manifest_path().exists(),
        "no estate.json survives a failed key provision:\n{}",
        stdout_of(&upgrade)
    );
    assert!(!s.key_path().exists(), "no db.key is made when the provision fails");
    let database = s.estate_dir().join(ESTATE_DATABASE);
    assert!(!database.exists(), "upgrade does not create the database");

    let opened = run(&s, &["preference", "list", "--db", ESTATE]);
    if database.exists() {
        let bytes = std::fs::read(&database).expect("read the database the first open created");
        assert_ne!(
            bytes.get(..16),
            Some(&b"SQLite format 3\0"[..]),
            "the first open creates no plaintext database"
        );
    } else {
        assert!(
            !opened.status.success(),
            "a first open with no key and no database refuses:\n{}\n{}",
            stdout_of(&opened),
            stderr_of(&opened)
        );
    }
    if record.manifest_path().exists() {
        assert_ne!(
            EstateCatalog::read_manifest(&record).expect("a manifest the open wrote reads").encryption,
            EstateManifestEncryption::Plaintext,
            "the first open writes no plaintext declaration"
        );
    }
}
