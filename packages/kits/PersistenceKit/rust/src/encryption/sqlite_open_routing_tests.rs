// codechi:test rit
//! Production opens and the R-78 pre-mint scan preserve SQLite initialization
//! refusals as `StorageError::SqliteInitializeFailed` through
//! `estate_encryption_error` (R-272). These vectors pin that mapping and its
//! Display text, while retaining each route's error type for other failures.
//! These unit vectors check the error mapping directly. Feature-gated
//! integration tests drive the public PK `sqlite_open_v2` gate using the real
//! EstateEncryption initialization seam re-exported by `test_support`, not
//! `SqliteStorage::new`. Storage/reopen/scan twins remain queued separately.
use super::*;
use super::refusal::refusal;
use crate::StorageError;

/// The Display text of `SqliteInitializeFailed { rc: 21 }`, pinned byte for byte.
const PINNED_REFUSAL_RC21: &str = concat!(
    "SQLite failed to initialise in this process (rc=21); every open routed through ",
    "sqliteOpenV2 is refused until the process restarts, and nothing was opened",
);

/// Only the initialization refusal is typed; other errors retain their text
/// in `BackendError`. Raw-connection helpers carry the pinned refusal text.
#[test]
fn open_refusal_carries_the_pinned_text() {
    let other = estate_encryption::MigrationError::CipherNotLinked;
    let other_text = other.to_string();
    assert_eq!(
        estate_encryption_error(other),
        StorageError::BackendError { underlying: other_text }
    );

    let mapped = estate_encryption_error(estate_encryption::MigrationError::SqliteInitializeFailed { rc: 21 });
    assert_eq!(mapped, StorageError::SqliteInitializeFailed { rc: 21 });
    assert_eq!(mapped.to_string(), PINNED_REFUSAL_RC21);
    match refusal(mapped) {
        rusqlite::Error::SqliteFailure(code, Some(message)) => {
            assert_eq!(i32::from(code.extended_code), rusqlite::ffi::SQLITE_CANTOPEN);
            assert_eq!(message, PINNED_REFUSAL_RC21);
        }
        other => panic!("expected SQLITE_CANTOPEN with refusal text, got {other:?}"),
    }
}

/// The pre-mint scan preserves the typed refusal but keeps other failures
/// `BackendUnavailable`, including the directory-listing failure.
#[test]
fn install_key_scan_preserves_the_typed_refusal_and_other_text() {
    let other = estate_encryption::MigrationError::InstallKeyUnavailable {
        path: "estates".into(),
        detail: "list the key directory: permission denied".into(),
    };
    let other_text = other.to_string();
    assert_eq!(
        install_key_scan_error(other),
        StorageError::BackendUnavailable { reason: other_text }
    );

    let mapped = install_key_scan_error(estate_encryption::MigrationError::SqliteInitializeFailed { rc: 21 });
    assert_eq!(mapped, StorageError::SqliteInitializeFailed { rc: 21 });
    assert_eq!(mapped.to_string(), PINNED_REFUSAL_RC21);
}
