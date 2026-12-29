// Shared setup of the open posture tests: scratch folders, the record-form
// backup seam, footprint checks and fixture names.

use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::InstallKeyBackup;
use persistence_kit::estate_migration::MigrationError;

use crate::estate_catalog::EstateCatalog;
use crate::estate_catalog::EstateManifest;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_format::EstateFormatVersion;
use super::{EstateOpenPosture, EstateOpenPostureError, EstateOpenPostureKind, RECORD_FORM_BACKUP};

/// A scratch directory removed when the returned guard drops, pass or panic.
pub(super) fn scratch(tag: &str) -> crate::test_scratch::ScratchDir {
    crate::test_scratch::ScratchDir::new(&format!("estate-open-posture-{tag}"))
}

/// Keep test key backups in the scratch directory, out of the user's home
/// (EstateEncryption Caller duty 5).
pub(super) fn scratch_backup(dir: &Path) -> InstallKeyBackup {
    InstallKeyBackup::Directory(dir.join("key-backup"))
}

/// Runs `body` with the record form (`resolve_with_key_origin`) given
/// `backup` on this thread instead of the platform default, so a record-form
/// test never touches `$HOME/.mootx01-key-backup`. The seam is cleared when
/// `body` returns or panics.
pub(super) fn with_record_form_backup<T>(backup: &InstallKeyBackup, body: impl FnOnce() -> T) -> T {
    /// Clears this thread's seam on drop.
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            RECORD_FORM_BACKUP.with(|seam| *seam.borrow_mut() = None);
        }
    }
    RECORD_FORM_BACKUP.with(|seam| *seam.borrow_mut() = Some(backup.clone()));
    let _reset = Reset;
    body()
}

/// The backup records in a scratch backup folder (none when it is absent).
pub(super) fn backup_records(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("key-backup")).map(|entries| entries.count()).unwrap_or(0)
}

/// The plaintext original a failed swap leaves behind as the
/// `estate.sqlite.pre-encryption` aside (R-93): a SQLite header and a body.
pub(super) const ORPHAN_ASIDE_BYTES: &[u8] = b"SQLite format 3\0 and a body";

/// The text the R-93 refusal carries for `aside`: the Display of
/// `MigrationError::PreEncryptionOrphan`, which the posture's
/// `PreEncryptionOrphan` error repeats as given.
pub(super) fn orphan_refusal_text(aside: &Path) -> String {
    MigrationError::PreEncryptionOrphan { recovery: aside.display().to_string() }.to_string()
}

/// Check that the canonical path is still absent after an orphan refusal,
/// then check the shared footprint with `assert_orphan_refusal_left_aside_and_no_key`.
pub(super) fn assert_orphan_refusal_wrote_nothing(dir: &Path, db: &Path, aside: &Path) {
    assert!(std::fs::symlink_metadata(db).is_err(), "no estate file was created at the canonical path");
    assert_orphan_refusal_left_aside_and_no_key(dir, aside);
}

/// What a refused orphan open leaves behind when the canonical name holds a
/// zero-length regular file (T13): that file is still there and still a
/// zero-length regular file, and the rest is `assert_orphan_refusal_left_aside_and_no_key`.
pub(super) fn assert_empty_orphan_refusal_wrote_nothing(dir: &Path, db: &Path, aside: &Path) {
    let meta = std::fs::symlink_metadata(db).expect("the zero-length canonical file is still there");
    assert!(meta.file_type().is_file() && meta.len() == 0, "the canonical file is still a zero-length regular file");
    assert_orphan_refusal_left_aside_and_no_key(dir, aside);
}

/// For any canonical state, check that an orphan refusal leaves no key or backup
/// record and preserves the aside byte for byte.
pub(super) fn assert_orphan_refusal_left_aside_and_no_key(dir: &Path, aside: &Path) {
    assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no key was minted beside the aside");
    assert_eq!(backup_records(dir), 0, "no backup record was written");
    assert_eq!(std::fs::read(aside).unwrap(), ORPHAN_ASIDE_BYTES.to_vec(), "the aside is left exactly as it was");
}

/// The name of an outcome as the shared fixture spells it.
pub(super) fn outcome_name(result: &Result<EstateOpenPosture, EstateOpenPostureError>) -> &'static str {
    match result {
        Ok(p) => match p.kind {
            EstateOpenPostureKind::NewEncrypted => "newEncrypted",
            EstateOpenPostureKind::NewPlaintextDeclared => "newPlaintextDeclared",
            EstateOpenPostureKind::ExistingEncrypted => "existingEncrypted",
            EstateOpenPostureKind::ExistingPlaintext => "existingPlaintext",
            EstateOpenPostureKind::Off => "off",
        },
        Err(EstateOpenPostureError::DeclarationContradictsEncryptedFile { .. }) => "declarationContradictsEncryptedFile",
        Err(EstateOpenPostureError::EncryptedEstateKeyMissing { .. }) => "encryptedEstateKeyMissing",
        Err(EstateOpenPostureError::KeyFileUnavailable { .. }) => "keyFileUnavailable",
        Err(EstateOpenPostureError::EncryptedManifestWithoutKey { .. }) => "encryptedManifestWithoutKey",
        Err(EstateOpenPostureError::EstateEncryptionOff { .. }) => "estateEncryptionOff",
        Err(EstateOpenPostureError::PlaintextDeclared { .. }) => "plaintextDeclared",
        Err(EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate { .. }) => "installKeyRefusedBesideEncryptedEstate",
        Err(EstateOpenPostureError::EstateFileHasOtherLinks { .. }) => "estateFileHasOtherLinks",
        Err(EstateOpenPostureError::PreEncryptionOrphan { .. }) => "preEncryptionOrphan",
        Err(EstateOpenPostureError::BackendHasNoDatabaseFile { .. }) => "backendHasNoDatabaseFile",
        Err(EstateOpenPostureError::ManifestRefused(_)) => "manifestRefused",
        Err(EstateOpenPostureError::NewEstateRefused(_)) => "newEstateRefused",
    }
}

/// Writes the record's own `estate.json` with the catalog's manifest writer,
/// and returns the catalog gate's answer on it (`manifest_encryption_of`).
/// The manifest carries the record's name, so the catalog's name check passes.
pub(super) fn write_estate_manifest(record: &EstateRecord, encryption: EstateManifestEncryption) -> Option<EstateManifestEncryption> {
    let manifest = EstateManifest::new(record.name.clone(), 44, EstateFormatVersion::CURRENT,
                                       encryption, "2026-10-18T00:00:00Z");
    EstateCatalog::write_manifest(&manifest, record).expect("the catalog writes the manifest");
    EstateOpenPosture::manifest_encryption_of(record).expect("the catalog's gate reads the manifest back")
}

/// The encryption a fixture row's `manifest` field names.
pub(super) fn manifest_encryption_named(word: &str) -> EstateManifestEncryption {
    match word {
        "encrypted" => EstateManifestEncryption::Encrypted,
        "plaintext" => EstateManifestEncryption::Plaintext,
        "off" => EstateManifestEncryption::Off,
        other => panic!("unknown manifest encryption {other}"),
    }
}

/// The text of the encrypted-manifest refusal. It names the database and the
/// manifest, says no key was ever made for the estate and that it was created
/// manifest-first, and is not the R-78 text.
pub(super) fn assert_encrypted_manifest_refusal_text(text: &str, db: &Path, manifest: &Path) {
    assert!(text.contains("no key was ever made for it"), "the refusal says no key was ever made: {text}");
    assert!(text.contains("created manifest-first"), "the refusal says the estate was created manifest-first: {text}");
    assert!(!text.contains("MOOTx01 will not make a new key"), "the refusal is not the R-78 text: {text}");
    assert!(text.contains(&db.display().to_string()), "the refusal names the database: {text}");
    assert!(text.contains(&manifest.display().to_string()), "the refusal names the manifest: {text}");
}

/// What a refused encrypted-manifest open leaves beside the database: no key
/// file, no backup record, and the manifest exactly as it was written. Each
/// caller checks the estate file itself, because an absent and an empty file
/// are left in different states.
pub(super) fn assert_encrypted_manifest_refusal_wrote_nothing(dir: &Path, manifest: &Path, manifest_bytes: &[u8]) {
    assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no db.key was written");
    assert_eq!(backup_records(dir), 0, "no backup record was written");
    assert_eq!(std::fs::read(manifest).unwrap(), manifest_bytes, "the manifest is left as written");
}
