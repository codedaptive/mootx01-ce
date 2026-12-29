// codechi:test rit
//! The posture recheck in `refresh_sqlite_manifest`. The refresh compares the declared
//! posture with the file as it is now, before the frozen early return, so a Plaintext or
//! Encrypted declaration the file contradicts is never written. An Off request is never a
//! mismatch. In the encryption-pending state (a plaintext file with a key beside it, R-32,
//! S-208) the refresh writes nothing; an `estate.json` it cannot read refuses
//! the refresh.

use super::refresh_sqlite_manifest;
use super::server_test_support::{
    earlier_manifest_at, encrypted_config, install_key_beside, key_bytes, manifest_bytes, older_manifest_at, record_in,
    PLAINTEXT_MAGIC,
};
use crate::test_scratch::ScratchDir;
use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateRecord};
use persistence_kit::EstateEncryptionConfig;

/// The reason a plaintext declaration gives when the file is not a plaintext SQLite database.
const REASON_PLAINTEXT_ON_NON_PLAINTEXT: &str = "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.";

/// The reason an encrypted declaration gives when the file is a plaintext SQLite database
/// and no install key (`db.key`) sits beside it. With a key beside it the file is in the
/// encryption-pending state (S-208) and the declaration is admitted, so this reason does not apply.
const REASON_ENCRYPTED_ON_PLAINTEXT: &str = "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.";

/// The refusal text the refresh returns for `record`: the database path, then `reason`.
fn refusal_for(record: &EstateRecord, reason: &str) -> String {
    let path_text = record.database_path().to_string_lossy().into_owned();
    format!("aria-mcp: cannot open SQLite estate at {path_text:?}: {reason}")
}

fn recorded_encryption(record: &EstateRecord) -> Option<EstateManifestEncryption> {
    record
        .manifest_path()
        .exists()
        .then(|| EstateCatalog::read_manifest(record).expect("estate.json reads").encryption)
}

/// A plaintext file under an encrypted declaration, with no key beside it. The refresh
/// refuses it and writes no `estate.json`, so no manifest records Encrypted over a plaintext file.
#[test]
fn encrypted_declaration_on_a_plaintext_file_is_refused_and_writes_no_manifest() {
    let scratch = ScratchDir::new("recheck-encrypted-on-plaintext");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    assert_eq!(
        refresh_sqlite_manifest(&record, &encrypted_config(), false, false),
        Err(refusal_for(&record, REASON_ENCRYPTED_ON_PLAINTEXT))
    );
    assert!(!record.manifest_path().exists(), "a refused refresh writes no estate.json");
}

/// The same mismatch with an earlier `estate.json` that records Plaintext, as a plaintext
/// estate's own open leaves it. The refusal leaves those bytes unchanged.
#[test]
fn encrypted_declaration_on_a_plaintext_file_leaves_an_earlier_estate_json_unchanged() {
    let scratch = ScratchDir::new("recheck-encrypted-on-plaintext-earlier");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let before = manifest_bytes(&record);
    assert_eq!(
        refresh_sqlite_manifest(&record, &encrypted_config(), false, false),
        Err(refusal_for(&record, REASON_ENCRYPTED_ON_PLAINTEXT))
    );
    assert_eq!(manifest_bytes(&record), before, "the refused refresh leaves the bytes of estate.json unchanged");
}

/// The recheck sits above the frozen early return. The mismatch is refused under the
/// frozen posture too, and that refresh writes nothing.
#[test]
fn encrypted_declaration_on_a_plaintext_file_is_refused_under_the_frozen_posture() {
    let scratch = ScratchDir::new("recheck-encrypted-on-plaintext-frozen");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    assert_eq!(
        refresh_sqlite_manifest(&record, &encrypted_config(), true, false),
        Err(refusal_for(&record, REASON_ENCRYPTED_ON_PLAINTEXT))
    );
    assert!(!record.manifest_path().exists(), "a refused frozen refresh writes no estate.json");
}

/// A non-plaintext file under a plaintext declaration, with a key beside it, which is the
/// shape of an encrypted estate. The refusal leaves the earlier Encrypted `estate.json` and
/// the key unchanged.
#[test]
fn plaintext_declaration_on_a_non_plaintext_file_is_refused_and_leaves_estate_json_unchanged() {
    let scratch = ScratchDir::new("recheck-plaintext-on-ciphertext");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), [0xA5u8; 32]).expect("the non-plaintext file is written");
    install_key_beside(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let manifest_before = manifest_bytes(&record);
    let key_before = key_bytes(&record);
    assert_eq!(
        refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, false),
        Err(refusal_for(&record, REASON_PLAINTEXT_ON_NON_PLAINTEXT))
    );
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused refresh leaves the bytes of estate.json unchanged");
    assert_eq!(key_bytes(&record), key_before, "the refused refresh leaves db.key unchanged");
}

#[test]
fn first_run_plaintext_file_with_a_key_beside_it_records_only_an_off_request() {
    let rows = [
        ("plaintext request", EstateEncryptionConfig::plaintext(), None),
        ("encrypted request", encrypted_config(), None),
        ("off request", EstateEncryptionConfig::off(), Some(EstateManifestEncryption::Off)),
    ];
    let mut failures = Vec::new();
    for (label, config, expected) in rows {
        let scratch = ScratchDir::new("recheck-first-run-key");
        let record = record_in(&scratch);
        std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
        install_key_beside(&record);
        let key_before = key_bytes(&record);
        let refreshed = refresh_sqlite_manifest(&record, &config, false, true);
        let recorded = recorded_encryption(&record);
        if refreshed != Ok(()) || recorded != expected || key_bytes(&record) != key_before {
            failures.push(format!("{label}: refresh {refreshed:?}, estate.json records {recorded:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Control: a plaintext file under a matching plaintext declaration, frozen, is admitted,
/// and the frozen refresh writes nothing.
#[test]
fn matching_plaintext_declaration_under_the_frozen_posture_writes_nothing() {
    let scratch = ScratchDir::new("recheck-plaintext-match-frozen");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    assert_eq!(refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), true, true), Ok(()));
    assert!(!record.manifest_path().exists(), "the frozen refresh writes no estate.json");
}

#[test]
fn matching_plaintext_declaration_writes_estate_json_only_for_a_new_database() {
    let rows = [
        ("new database records Plaintext", true, Some(EstateManifestEncryption::Plaintext)),
        ("existing estate without estate.json gets none written", false, None),
    ];
    let mut failures = Vec::new();
    for (label, writes_manifest, expected) in rows {
        let scratch = ScratchDir::new("recheck-plaintext-match");
        let record = record_in(&scratch);
        std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
        let refreshed = refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, writes_manifest);
        let recorded = recorded_encryption(&record);
        if refreshed != Ok(()) || recorded != expected {
            failures.push(format!("{label}: refresh {refreshed:?}, estate.json records {recorded:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn matching_plaintext_declaration_leaves_an_older_estate_json_unchanged() {
    let scratch = ScratchDir::new("recheck-plaintext-match-older");
    let record = record_in(&scratch);
    std::fs::write(record.database_path(), PLAINTEXT_MAGIC).expect("the plaintext header is written");
    older_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let before = manifest_bytes(&record);
    assert_eq!(refresh_sqlite_manifest(&record, &EstateEncryptionConfig::plaintext(), false, true), Ok(()));
    assert_eq!(manifest_bytes(&record), before, "an open leaves the bytes of an existing estate.json unchanged");
}

/// An Off request is admitted on an absent, zero-byte or plaintext file, whether or not a key sits
/// beside it. The refresh writes `estate.json` recording Off for a new database and none for
/// an existing one.
#[test]
fn off_request_is_never_a_mismatch_and_records_off() {
    let rows: [(&str, Option<&[u8]>, bool, bool, Option<EstateManifestEncryption>); 4] = [
        ("absent file, db.key beside", None, true, true, Some(EstateManifestEncryption::Off)),
        ("zero-byte file, db.key beside", Some(b""), true, true, Some(EstateManifestEncryption::Off)),
        ("plaintext file, db.key beside", Some(PLAINTEXT_MAGIC), true, false, None),
        ("absent file, no key", None, false, true, Some(EstateManifestEncryption::Off)),
    ];
    let mut failures = Vec::new();
    for (label, file, key_beside, writes_manifest, expected) in rows {
        let scratch = ScratchDir::new("recheck-off");
        let record = record_in(&scratch);
        if let Some(bytes) = file {
            std::fs::write(record.database_path(), bytes).expect("the estate file is written");
        }
        if key_beside {
            install_key_beside(&record);
        }
        let refreshed = refresh_sqlite_manifest(&record, &EstateEncryptionConfig::off(), false, writes_manifest);
        let recorded = recorded_encryption(&record);
        if refreshed != Ok(()) || recorded != expected {
            failures.push(format!("{label}: refresh {refreshed:?}, estate.json records {recorded:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
