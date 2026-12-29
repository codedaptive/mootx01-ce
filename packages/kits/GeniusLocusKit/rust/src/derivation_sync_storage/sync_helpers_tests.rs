use super::sync_helpers::failure;
use convergence_kit::types::SyncError;
use persistence_kit::StorageError;

#[test]
fn failure_distinguishes_schema_refusals_from_transport_failures() {
    for (error, expected) in [
        (
            StorageError::SchemaMismatch { expected: 2, actual: 3 },
            SyncError::SchemaNewerThanBuild { detail: "schema mismatch: expected v2, got v3".into() },
        ),
        (
            StorageError::FrozenSchemaRequiresMigration {
                kit_id: "LocusKit".into(), stored_version: 21, declared_version: 22,
            },
            SyncError::SchemaUpgradeRequired {
                detail: "frozen schema requires migration: LocusKit; run mootx01 upgrade".into(),
            },
        ),
        (
            StorageError::StorageLayoutRequiresMigration { stored_version: 0, current_version: 1 },
            SyncError::SchemaUpgradeRequired {
                detail: "storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade".into(),
            },
        ),
        (
            StorageError::BackendUnavailable { reason: "offline".into() },
            SyncError::TransportFailure { detail: "backend unavailable: offline".into() },
        ),
    ] {
        assert_eq!(failure(error), expected);
    }
}
