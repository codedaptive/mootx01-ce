// codechi:test zut
use observer_sink::{ObserverSinkError, StatsStore};
use persistence_kit::StorageError;

/// The refusal reason, byte-identical in both ports (OBSERVERSINK_SPEC §4.5, "The not-open refusal").
const EXPECTED_NOT_OPEN_REASON: &str =
    "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened";

// ─────────────────────────────────────────────────────────────────────────────
// Vector 5: the predicate identifies exactly the refusal
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn not_open_refusal_is_identified() {
    assert_eq!(StatsStore::NOT_OPEN_REASON, EXPECTED_NOT_OPEN_REASON);

    let refusal = StorageError::BackendUnavailable {
        reason: StatsStore::NOT_OPEN_REASON.to_string(),
    };
    assert!(StatsStore::is_not_open_refusal(&refusal));

    let wrapped_refusal = ObserverSinkError::Storage(StorageError::BackendUnavailable {
        reason: StatsStore::NOT_OPEN_REASON.to_string(),
    });
    assert!(StatsStore::is_not_open_refusal(&wrapped_refusal));

    let other_reason = StorageError::BackendUnavailable {
        reason: "database is locked".to_string(),
    };
    assert!(!StatsStore::is_not_open_refusal(&other_reason));

    let wrapped_other_reason = ObserverSinkError::Storage(StorageError::BackendUnavailable {
        reason: "disk unplugged".to_string(),
    });
    assert!(!StatsStore::is_not_open_refusal(&wrapped_other_reason));
    assert!(!StatsStore::is_not_open_refusal(&ObserverSinkError::MigrationRequired {
        stored: 6,
        required: 7,
    }));

    let other_case = StorageError::InvalidQuery {
        detail: StatsStore::NOT_OPEN_REASON.to_string(),
    };
    assert!(!StatsStore::is_not_open_refusal(&other_case));
}

#[test]
fn migration_required_description() {
    let error = ObserverSinkError::MigrationRequired { stored: 6, required: 7 };
    assert_eq!(
        error.to_string(),
        "ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade"
    );
}
