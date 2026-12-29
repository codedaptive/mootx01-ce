// codechi:test rit
//! The posture recheck in `refresh_sqlite_manifest` in the encryption-pending state (a
//! plaintext file with a key beside it, R-32, S-208, ADR 0307): the refresh writes nothing.
//! An `estate.json` stays byte for byte, at an older format too, none is written when there
//! is none, and the refresh refuses when it cannot read the `estate.json`.

use super::refresh_sqlite_manifest;
use super::server_test_support::{
    earlier_manifest_at, encrypted_config, install_key_beside, key_bytes, manifest_bytes, older_manifest_at, record_in,
    OLDER_FORMAT, PLAINTEXT_MAGIC,
};
use crate::test_scratch::ScratchDir;
use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateOpenPosture, EstateRecord};
use persistence_kit::EstateEncryptionConfig;

/// The encryption-pending state (R-32, S-208) at the refresh: a plaintext file with an
/// install key beside it. The header is the plaintext database's, and the key is the
/// stand-in `install_key_beside` writes, which the refresh reads only as an entry. Before
/// returning it checks that the pending predicate answers true for the record.
fn pending_plaintext_file(record: &EstateRecord) {
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    install_key_beside(record);
    assert_eq!(
        EstateOpenPosture::encryption_pending(record),
        Ok(true),
        "precondition: a plaintext file with db.key beside it is encryption pending"
    );
}

/// The pending state with a Plaintext request and an earlier `estate.json` declaring
/// Encrypted (R-32, S-208). The refresh is admitted and writes nothing: `estate.json` and
/// the key keep their bytes.
#[test]
fn pending_plaintext_file_refreshed_as_plaintext_keeps_the_declared_encryption() {
    let scratch = ScratchDir::new("recheck-pending-plaintext-request");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);
    assert_eq!(refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, false), Ok(()));
    assert_eq!(manifest_bytes(&record), manifest_before, "the refresh leaves the bytes of estate.json unchanged");
    assert_eq!(key_bytes(&record), key_before, "the refresh leaves db.key unchanged");
}

/// The pending state with an Encrypted request and an earlier `estate.json` declaring
/// Encrypted (R-32, S-208). The file is plaintext, so the Encrypted request is admitted only
/// because an install key sits beside the file: S-208's encryption-pending exception. The
/// refresh writes nothing, and the bytes of `estate.json` and the key are unchanged.
#[test]
fn pending_plaintext_file_refreshed_as_encrypted_keeps_the_declared_encryption() {
    let scratch = ScratchDir::new("recheck-pending-encrypted-request");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);
    assert_eq!(refresh_sqlite_manifest(&record, &encrypted_config(), false, false), Ok(()));
    assert_eq!(manifest_bytes(&record), manifest_before, "the refresh leaves the bytes of estate.json unchanged");
    assert_eq!(key_bytes(&record), key_before, "the refresh leaves db.key unchanged");
}

/// The pending state with an Encrypted request and an earlier `estate.json` declaring
/// Plaintext (R-32, S-208, S-172 part 1). The request does not change the owner's
/// declaration: the refresh is admitted and writes nothing, so `estate.json` is unchanged.
#[test]
fn pending_plaintext_file_refreshed_as_encrypted_keeps_a_declared_plaintext_encryption() {
    let scratch = ScratchDir::new("recheck-pending-encrypted-request-declared-plaintext");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let manifest_before = manifest_bytes(&record);
    assert_eq!(refresh_sqlite_manifest(&record, &encrypted_config(), false, false), Ok(()));
    assert_eq!(manifest_bytes(&record), manifest_before, "the refresh leaves the bytes of estate.json unchanged");
    assert_eq!(
        EstateCatalog::read_manifest(&record).expect("estate.json reads").encryption,
        EstateManifestEncryption::Plaintext,
        "the declaration stays Plaintext"
    );
}

/// The pending state (R-32, S-208) with an earlier `estate.json` that declares Encrypted at
/// `OLDER_FORMAT` and an older composite schema, refreshed under a Plaintext request. The
/// refresh writes nothing (ADR 0307): `estate.json` keeps its bytes, so it still reads at the
/// older format and schema. The estate file still begins with the plaintext header, and the
/// key keeps its bytes.
#[test]
fn pending_plaintext_file_refreshed_as_plaintext_leaves_an_older_encrypted_manifest_unchanged() {
    let scratch = ScratchDir::new("recheck-pending-plaintext-older-manifest");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    let older_schema = older_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let before = EstateCatalog::read_manifest(&record).expect("the older estate.json reads");
    assert_eq!(before.format_version, OLDER_FORMAT, "precondition: estate.json is at the older format");
    assert_eq!(before.schema_version, older_schema, "precondition: estate.json is at the older schema");
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);

    assert_eq!(refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, false), Ok(()));

    assert_eq!(manifest_bytes(&record), manifest_before, "the refresh leaves the bytes of estate.json unchanged");
    let after = EstateCatalog::read_manifest(&record).expect("estate.json reads after the refresh");
    assert_eq!(after.format_version, OLDER_FORMAT, "estate.json stays at the older format");
    assert_eq!(after.schema_version, older_schema, "estate.json stays at the older schema");
    assert!(
        std::fs::read(record.database_path()).expect("the estate file reads").starts_with(PLAINTEXT_MAGIC),
        "the refresh leaves the plaintext header of the estate file as it was"
    );
    assert_eq!(key_bytes(&record), key_before, "the refresh leaves db.key unchanged");
}

/// The pending state (R-32, S-208) with an `estate.json` the catalog refuses to read (bytes
/// that are not a JSON object), refreshed under a Plaintext request. It defends the pending
/// branch of `require_refreshable_manifest`, which `refresh_sqlite_manifest` runs before it
/// writes: the declaration cannot be read, so the refresh returns a refusal that says "could
/// not be read" and writes nothing. `estate.json` and the key keep their bytes.
#[test]
fn pending_plaintext_file_with_an_unreadable_manifest_refreshed_as_plaintext_is_refused_and_leaves_it_unchanged() {
    let scratch = ScratchDir::new("recheck-pending-plaintext-unreadable-manifest");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    std::fs::write(record.manifest_path(), b"not a manifest\n").expect("the unreadable estate.json is written");
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);

    let refusal = refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, false)
        .expect_err("a manifest that cannot be read refuses the refresh");
    assert!(refusal.contains("could not be read"), "{refusal}");
    assert!(refusal.contains(record.manifest_path().display().to_string().as_str()), "{refusal}");
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused refresh leaves the bytes of estate.json unchanged");
    assert_eq!(key_bytes(&record), key_before, "the refused refresh leaves db.key unchanged");
}

/// The same unreadable `estate.json` in the pending state (R-32, S-208), refreshed under an
/// Encrypted request. It defends the same pending branch of `require_refreshable_manifest`
/// with the other request: the pending state admits the Encrypted request, and the
/// unreadable declaration still stops the refresh with a refusal that says "could not be
/// read", writing nothing.
#[test]
fn pending_plaintext_file_with_an_unreadable_manifest_refreshed_as_encrypted_is_refused_and_leaves_it_unchanged() {
    let scratch = ScratchDir::new("recheck-pending-encrypted-unreadable-manifest");
    let record = record_in(&scratch);
    pending_plaintext_file(&record);
    std::fs::write(record.manifest_path(), b"not a manifest\n").expect("the unreadable estate.json is written");
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);

    let refusal = refresh_sqlite_manifest(&record, &encrypted_config(), false, false)
        .expect_err("a manifest that cannot be read refuses the refresh");
    assert!(refusal.contains("could not be read"), "{refusal}");
    assert!(refusal.contains(record.manifest_path().display().to_string().as_str()), "{refusal}");
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused refresh leaves the bytes of estate.json unchanged");
    assert_eq!(key_bytes(&record), key_before, "the refused refresh leaves db.key unchanged");
}
