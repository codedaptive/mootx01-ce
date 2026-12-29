// The storage-ledger kit-id capsule's entry points on the coordinator.

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use persistence_kit::{SchemaKitRenameOutcome, Storage};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

use super::{
    StorageLedgerKitIdMigrationError, StorageLedgerKitIdMigrationReport, StorageLedgerKitIdRename,
    STORAGE_LEDGER_KIT_ID_RENAMES,
};

/// Extension trait that adds the GLK 1.4 → 1.5 capsule to `EstateCoordinator`.
pub trait StorageLedgerKitIdMigrationExt {
    fn rewrite_storage_ledger_kit_ids(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
    ) -> Result<StorageLedgerKitIdMigrationReport, StorageLedgerKitIdMigrationError>;

    fn run_storage_ledger_kit_id_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<StorageLedgerKitIdMigrationReport, StorageLedgerKitIdMigrationError>;
}

/// One pair through `Storage::rename_schema_kit`. Rows under both ids mean a
/// post-rename runtime already opened this estate under the new id, or the
/// old row was restored by hand; the capsule leaves both rows and the
/// operator decides.
fn rename(
    storage: &dyn Storage,
    pair: StorageLedgerKitIdRename,
) -> Result<SchemaKitRenameOutcome, StorageLedgerKitIdMigrationError> {
    storage
        .rename_schema_kit(pair.from, pair.to)
        .map_err(|e| StorageLedgerKitIdMigrationError::RenameFailed {
            kit_id: pair.from.to_string(),
            reason: e.to_string(),
        })
}

impl StorageLedgerKitIdMigrationExt for EstateCoordinator {
    fn rewrite_storage_ledger_kit_ids(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
    ) -> Result<StorageLedgerKitIdMigrationReport, StorageLedgerKitIdMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let storage = self
            .migration_storage(handle)
            .ok_or_else(|| StorageLedgerKitIdMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            })?;
        let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
        let vector_store = rename(storage.as_ref(), pairs.vector_store)?;
        let representation_claims = rename(storage.as_ref(), pairs.representation_claims)?;
        Ok(StorageLedgerKitIdMigrationReport {
            vector_store,
            representation_claims,
        })
    }

    fn run_storage_ledger_kit_id_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<StorageLedgerKitIdMigrationReport, StorageLedgerKitIdMigrationError> {
        require_schema_upgrade_admission(admission)?;
        // Step 1: the rewrite (idempotent).
        let report = self.rewrite_storage_ledger_kit_ids(handle, admission)?;

        let storage = self
            .migration_storage(handle)
            .ok_or_else(|| StorageLedgerKitIdMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            })?;
        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(EstateFormatVersion::V1_5, now_millis)
            .map_err(|e| StorageLedgerKitIdMigrationError::StampFailed {
                reason: e.to_string(),
            })?;
        Ok(report)
    }
}
