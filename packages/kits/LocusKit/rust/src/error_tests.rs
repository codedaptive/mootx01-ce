// codechi:test rit
use super::*;
use persistence_kit::StorageError;

#[test]
fn storage_displays_as_database_unavailable() {
    let cases = [
        (StorageError::TransactionConflict { detail: "row busy".into() },
         "DatabaseUnavailable: transaction conflict: row busy"),
        (StorageError::BackendUnavailable { reason: "down".into() },
         "DatabaseUnavailable: backend unavailable: down"),
    ];
    for (storage, expected) in cases {
        assert_eq!(LocusKitError::Storage(storage).to_string(), expected);
    }
}

#[test]
fn database_unavailable_equality() {
    let a = LocusKitError::DatabaseUnavailable("disk full".to_string());
    let b = LocusKitError::DatabaseUnavailable("disk full".to_string());
    assert_eq!(a, b);
}

#[test]
fn drawer_not_found() {
    let err = LocusKitError::DrawerNotFound {
        id: "d-001".to_string(),
    };
    assert_eq!(
        err,
        LocusKitError::DrawerNotFound {
            id: "d-001".to_string()
        }
    );
}

#[test]
fn tunnel_not_found() {
    let err = LocusKitError::TunnelNotFound {
        id: "t-001".to_string(),
    };
    assert_eq!(
        err,
        LocusKitError::TunnelNotFound {
            id: "t-001".to_string()
        }
    );
}

#[test]
fn diary_entry_not_found() {
    let err = LocusKitError::DiaryEntryNotFound {
        id: "de-001".to_string(),
    };
    assert_eq!(
        err,
        LocusKitError::DiaryEntryNotFound {
            id: "de-001".to_string()
        }
    );
}

#[test]
fn schema_too_new() {
    let err = LocusKitError::SchemaTooNew {
        found: 5,
        expected: 3,
    };
    match &err {
        LocusKitError::SchemaTooNew { found, expected } => {
            assert_eq!(*found, 5);
            assert_eq!(*expected, 3);
        }
        _ => panic!("wrong variant"),
    }
}

#[test]
fn invalid_content() {
    let err = LocusKitError::InvalidContent("wing must not be empty".to_string());
    assert_eq!(
        err,
        LocusKitError::InvalidContent("wing must not be empty".to_string())
    );
}

#[test]
fn discipline_violation_carries_raw_values() {
    let err = LocusKitError::DisciplineViolation {
        from: 9, // arbitrary raw value (tombstoned is 33 in the scale-gapped layout)
        to: 0,   // active raw value
        reason: "terminal rows cannot transition".to_string(),
    };
    match &err {
        LocusKitError::DisciplineViolation { from, to, reason } => {
            assert_eq!(*from, 9);
            assert_eq!(*to, 0);
            assert_eq!(reason, "terminal rows cannot transition");
        }
        _ => panic!("wrong variant"),
    }
}

#[test]
fn all_seventeen_cases_are_distinct() {
    let variants: Vec<LocusKitError> = vec![
        LocusKitError::DatabaseUnavailable("x".to_string()),
        LocusKitError::DrawerNotFound { id: "x".to_string() },
        LocusKitError::TunnelNotFound { id: "x".to_string() },
        LocusKitError::DiaryEntryNotFound { id: "x".to_string() },
        LocusKitError::RecallTraceItemNotFound { id: "x".to_string() },
        LocusKitError::SqliteError("x".to_string()),
        LocusKitError::SchemaTooNew { found: 1, expected: 0 },
        LocusKitError::InvalidContent("x".to_string()),
        LocusKitError::DisciplineViolation { from: 0, to: 1, reason: "x".to_string() },
        LocusKitError::CorruptStoredValue {
            table: "drawers".to_string(),
            column: "lineageID".to_string(),
            stored_text: "NOT-A-UUID".to_string(),
        },
        LocusKitError::NotSupported("feature not yet implemented".to_string()),
        LocusKitError::WithdrawnDatasetHandle {
            dataset_id: uuid::Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
        },
        LocusKitError::TunnelNoLongerProposed {
            id: "t-occ".to_string(),
        },
        LocusKitError::unconverted_canonical_payload(),
        LocusKitError::HlcCounterExhausted,
        LocusKitError::MigrationRequired { stored: 12, required: 25 },
        LocusKitError::Storage(StorageError::TransactionConflict { detail: "x".into() }),
    ];
    assert_eq!(variants.len(), 17);
    for (i, a) in variants.iter().enumerate() {
        for (j, b) in variants.iter().enumerate() {
            if i == j {
                assert_eq!(a, b, "variant {i} should equal itself");
            } else {
                assert_ne!(a, b, "variant {i} should not equal variant {j}");
            }
        }
    }
}
