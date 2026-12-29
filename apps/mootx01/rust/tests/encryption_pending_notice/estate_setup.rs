use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{
    EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord, EstateRecordKind,
};

use super::scratch::{backup_folder, run, stderr_of, Scratch, DEFAULT_ESTATE, ESTATE, ESTATE_DATABASE};

/// Key bytes written beside the plaintext estate. Opening a plaintext file never
/// loads the key, so the bytes need not be a usable key; the read-only test
/// checks they are unchanged afterwards.
pub(super) const KEY_BYTES: [u8; 32] = [0x5a; 32];

/// Register a plaintext estate named `work` through the binary, and optionally
/// put a key beside its database.
pub(super) fn plaintext_estate(scratch: &Scratch, with_key: bool) {
    let out = run(scratch, &["db", "create", ESTATE, "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "setup: db create --no-encrypt must succeed:\n{}",
        stderr_of(&out)
    );
    if with_key {
        std::fs::write(scratch.key_path(), KEY_BYTES).expect("setup: write db.key beside the estate");
    }
}

pub(super) fn plaintext_with_key_and_no_manifest(scratch: &Scratch) {
    plaintext_estate(scratch, true);
    std::fs::remove_file(estate_record(scratch).manifest_path()).expect("setup: remove estate.json");
}

/// Register an encrypted estate named `work` through the binary. Its database,
/// the key beside it and the install-key backup record are all made.
pub(super) fn encrypted_estate(scratch: &Scratch) {
    let out = run(scratch, &["db", "create", ESTATE, "--no-sensitive-tiers"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "setup: db create must succeed:\n{}",
        stderr_of(&out)
    );
}

/// The estate's registered SQLite record, as the catalog holds it.
pub(super) fn estate_record(scratch: &Scratch) -> EstateRecord {
    EstateRecord::with(ESTATE, scratch.estate_dir(), EstateRecordKind::Registered, EstateBackend::Sqlite)
}

/// Removes the estate's database file and its SQLite sidecars.
pub(super) fn remove_database_files(scratch: &Scratch) {
    for suffix in ["", "-wal", "-shm"] {
        let path = scratch.estate_dir().join(format!("{ESTATE_DATABASE}{suffix}"));
        if path.exists() { std::fs::remove_file(path).unwrap(); }
    }
}

/// Writes the estate's manifest through the owner API with the given format stamp
/// and posture. The name, schema version and creation stamp are the ones the create
/// wrote, so only the two fields under test differ.
pub(super) fn declare(scratch: &Scratch, format: EstateFormatVersion, encryption: EstateManifestEncryption) {
    let record = estate_record(scratch);
    let existing = EstateCatalog::read_manifest(&record).expect("setup: read the manifest the create wrote");
    let manifest = EstateManifest { format_version: format, encryption, ..existing };
    EstateCatalog::write_manifest(&manifest, &record).expect("setup: write the declaration");
}

pub(super) fn restamp_default_plaintext_at_v118(scratch: &Scratch) {
    let record = EstateRecord::with(
        DEFAULT_ESTATE, scratch.default_estate_dir(), EstateRecordKind::Registered, EstateBackend::Sqlite,
    );
    let existing = EstateCatalog::read_manifest(&record).expect("setup: read the default estate's declaration");
    assert_eq!(existing.encryption, EstateManifestEncryption::Plaintext, "setup: install --no-encrypt declared plaintext");
    let manifest = EstateManifest { format_version: EstateFormatVersion::V1_18, ..existing };
    EstateCatalog::write_manifest(&manifest, &record).expect("setup: write the default estate's 1.18 declaration");
}

/// The shape every repair gate starts from: a registered plaintext estate with no
/// database file, no key, no key backup and no legacy marker, declared at format
/// 1.18. An estate stamped below 1.19 may carry a plaintext declaration written
/// before its database existed (`EstateFormatVersion::V1_19` documents this).
pub(super) fn v118_plaintext_without_database(scratch: &Scratch) {
    plaintext_estate(scratch, false);
    remove_database_files(scratch);
    declare(scratch, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    assert!(!estate_record(scratch).legacy_encryption_opt_out_path().exists(), "setup: no legacy marker");
    assert!(!scratch.key_path().exists(), "setup: no db.key");
    assert!(!backup_folder(scratch).exists(), "setup: no key backup folder");
    assert!(!scratch.estate_dir().join(ESTATE_DATABASE).exists(), "setup: no database file");
}
