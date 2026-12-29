// codechi:test rit
// Unit tests for `reason_after_refused_create`.

use persistence_kit::estate_migration::MigrationError;

use super::reason_after_refused_create::reason_after_refused_create;

const KEY_PATH: &str = "/estates/db.key";
const RECORD_PATH: &str = "/backup/record.bin";

fn unrecoverable() -> MigrationError {
    MigrationError::InstallKeyUnrecoverable {
        path: KEY_PATH.to_string(),
        backup: RECORD_PATH.to_string(),
        detail: "key file absent; backup record unusable".to_string(),
    }
}

/// A key file that appeared between the load and the create names the key
/// path. That refusal is the true cause, so the create's text is kept.
#[test]
fn a_refusal_naming_the_key_path_keeps_the_create_error() {
    let create = MigrationError::InstallKeyExists {
        path: KEY_PATH.to_string(),
    };
    let expected = create.to_string();
    let got = reason_after_refused_create(create, KEY_PATH, unrecoverable());
    assert_eq!(got, expected);
    assert!(got.contains("already exists"), "{got}");
    assert!(!got.contains("will not make a new key"), "{got}");
}

/// A backup record in the way names the record, not the key path. The
/// reported reason is the load's fix-it, which says no new key will be made
/// and names the record. The create's "already exists" text must not reach
/// the user.
#[test]
fn a_refusal_naming_a_backup_record_reports_the_load_error() {
    let create = MigrationError::InstallKeyExists {
        path: RECORD_PATH.to_string(),
    };
    let got = reason_after_refused_create(create, KEY_PATH, unrecoverable());
    assert_eq!(got, unrecoverable().to_string());
    assert!(got.contains("will not make a new key"), "{got}");
    assert!(got.contains(RECORD_PATH), "{got}");
    assert!(!got.contains("already exists"), "{got}");
}

/// Every other create error keeps the create's own text, whatever the load said.
#[test]
fn other_create_errors_keep_the_create_error() {
    let create = MigrationError::InstallKeyUnavailable {
        path: KEY_PATH.to_string(),
        detail: "inspect: permission denied".to_string(),
    };
    let expected = create.to_string();
    let got = reason_after_refused_create(create, KEY_PATH, unrecoverable());
    assert_eq!(got, expected);
}

/// R-78 (MOOT_MGR_SPEC §12, Start order): a create refused because the directory holds an
/// encrypted estate reports the create's own text. That text names the key path, the backup
/// record and the estate, and it is not the "already exists" refusal. The refusal writes
/// nothing, so no fix-it text about a record is substituted.
#[test]
fn a_refusal_over_an_encrypted_estate_keeps_the_create_error() {
    let create = MigrationError::InstallKeyMissingForEncryptedEstate {
        path: KEY_PATH.to_string(),
        backup: RECORD_PATH.to_string(),
        estate: "estate.json".to_string(),
    };
    let expected = create.to_string();
    let got = reason_after_refused_create(create, KEY_PATH, unrecoverable());
    assert_eq!(got, expected);
    assert!(got.contains("is an encrypted estate"), "{got}");
    assert!(got.contains(KEY_PATH) && got.contains(RECORD_PATH), "{got}");
    assert!(!got.contains("already exists"), "{got}");
}
