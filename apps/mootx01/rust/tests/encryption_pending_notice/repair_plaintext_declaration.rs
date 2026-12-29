// codechi:test rit

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateCatalog, EstateManifestEncryption};

use super::estate_setup::{declare, estate_record, plaintext_estate, v118_plaintext_without_database};
use super::scratch::{backup_folder, run, stderr_of, stdout_of, Scratch, ESTATE, ESTATE_DATABASE};

/// Runs `upgrade`, then the first open, for a declaration the repair must leave
/// alone, and asserts it stayed Plaintext: upgrade succeeds, the manifest still
/// declares plaintext, no key or backup is made, and the first open writes a
/// plaintext database.
fn upgrade_then_open_keeps_plaintext(scratch: &Scratch) {
    let database = scratch.estate_dir().join(ESTATE_DATABASE);
    let record = estate_record(scratch);
    let upgrade = run(scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(upgrade.status.success(), "upgrade must succeed:\n{}\n{}", stdout_of(&upgrade), stderr_of(&upgrade));
    assert_eq!(
        EstateCatalog::read_manifest(&record).expect("the manifest reads after upgrade").encryption,
        EstateManifestEncryption::Plaintext,
        "the declaration stays Plaintext"
    );
    assert!(!scratch.key_path().exists(), "no db.key is made for a plaintext declaration");
    assert!(!backup_folder(scratch).exists(), "no key backup is made for a plaintext declaration");
    let opened = run(scratch, &["preference", "list", "--db", ESTATE]);
    assert!(opened.status.success(), "first open must succeed:\n{}\n{}", stdout_of(&opened), stderr_of(&opened));
    let bytes = std::fs::read(&database).expect("the first open leaves the database in place");
    assert!(bytes.len() >= 16, "the database holds a header");
    assert_eq!(&bytes[..16], b"SQLite format 3\0", "the first open writes a plaintext database");
}

/// Gate (b2): a 1.18 plaintext declaration beside the legacy no-encrypt marker. The
/// retire step runs first: it folds the marker into a 1.19 plaintext manifest and
/// removes the marker, so the repair has nothing left to do and the estate stays
/// plaintext. The marker clause in the repair condition covers a retire that fails.
/// The marker is an existence-only file, so its content is not read here. Real
/// binary subprocesses (upgrade, then open).
#[test]
fn upgrade_v118_plaintext_with_legacy_marker_stays_plaintext() {
    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    let record = estate_record(&s);
    let marker = record.legacy_encryption_opt_out_path();
    std::fs::write(&marker, b"").expect("setup: write the legacy no-encrypt marker");
    upgrade_then_open_keeps_plaintext(&s);
    assert!(!marker.exists(), "the retire step removes the legacy marker");
    assert_eq!(
        EstateCatalog::read_manifest(&record).expect("the manifest reads").format_version,
        EstateFormatVersion::V1_19,
        "the retire step stamps the declaration 1.19"
    );
}

fn upgrade_clears_declaration_without_key(scratch: &Scratch) {
    let record = estate_record(scratch);
    assert!(!record.legacy_encryption_opt_out_path().exists(), "setup: no legacy marker");
    let upgrade = run(scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(upgrade.status.success(), "upgrade must succeed:\n{}\n{}", stdout_of(&upgrade), stderr_of(&upgrade));
    assert!(!record.manifest_path().exists(), "upgrade clears estate.json");
    assert!(!scratch.key_path().exists(), "no db.key is made");
    assert!(!backup_folder(scratch).exists(), "no key backup is made");
}

#[test]
fn upgrade_v118_plaintext_with_plaintext_database_clears_declaration() {
    let s = Scratch::new();
    plaintext_estate(&s, false);
    let database = s.estate_dir().join(ESTATE_DATABASE);
    assert!(
        std::fs::metadata(&database).expect("setup: the create wrote the database").len() > 0,
        "setup: the database is non-empty"
    );
    declare(&s, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    upgrade_clears_declaration_without_key(&s);
}

#[test]
fn upgrade_v118_plaintext_with_zero_length_database_clears_declaration() {
    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    std::fs::write(s.estate_dir().join(ESTATE_DATABASE), b"").expect("setup: write a zero-length database");
    upgrade_clears_declaration_without_key(&s);
}
