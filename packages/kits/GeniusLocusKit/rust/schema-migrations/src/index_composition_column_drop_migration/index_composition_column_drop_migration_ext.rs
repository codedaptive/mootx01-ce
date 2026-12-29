//! The 1.5 → 1.6 index-composition column-drop capsule's entry point on the coordinator.

use corpus_kit::index_state_store::CorpusIndexStateStore;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use crate::migrate_unrecorded_schema::migrate_unrecorded_schema;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::sync::Arc;

use super::{IndexCompositionColumnDropMigrationError, IndexCompositionColumnDropMigrationReport};

/// Extension trait that adds the GLK 1.5 → 1.6 capsule to `EstateCoordinator`.
pub trait IndexCompositionColumnDropMigrationExt {
    fn run_index_composition_column_drop_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<IndexCompositionColumnDropMigrationReport, IndexCompositionColumnDropMigrationError>;
}

impl IndexCompositionColumnDropMigrationExt for EstateCoordinator {
    fn run_index_composition_column_drop_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<IndexCompositionColumnDropMigrationReport, IndexCompositionColumnDropMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let storage = self.migration_storage(handle).ok_or_else(|| {
            IndexCompositionColumnDropMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            }
        })?;

        let declaration = CorpusIndexStateStore::schema_declaration();
        migrate_unrecorded_schema(storage.as_ref(), &declaration, 2, admission)
            .map_err(|error| match error {
                SchemaMigrationError::NotAdmitted(error) => IndexCompositionColumnDropMigrationError::NotAdmitted(error),
                SchemaMigrationError::Storage(error) => IndexCompositionColumnDropMigrationError::LadderFailed {
                    reason: error.to_string(),
                },
            })?;
        let checkpoint_schema_version = storage
            .current_schema_version_for(&declaration.kit_id)
            .map_err(|e| IndexCompositionColumnDropMigrationError::LadderFailed {
                reason: format!("checkpoint ledger read failed: {e}"),
            })?;

        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(EstateFormatVersion::V1_6, now_millis)
            .map_err(|e| IndexCompositionColumnDropMigrationError::StampFailed {
                reason: e.to_string(),
            })?;
        Ok(IndexCompositionColumnDropMigrationReport {
            checkpoint_schema_version,
            format: EstateFormatVersion::V1_6,
        })
    }
}
