use corpus_kit::CLAIMS_CONSUMER;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use crate::require_schema_upgrade_admission;
use crate::synapse_error_description::synapse_error_description;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::sync::Arc;
use synapsekit::{VectorRepresentationClaims, VectorStore};

use super::{WholeRecordFloatVacuumMigrationError, WholeRecordFloatVacuumMigrationReport};

pub trait WholeRecordFloatVacuumMigrationExt {
    fn run_whole_record_float_vacuum_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<WholeRecordFloatVacuumMigrationReport, WholeRecordFloatVacuumMigrationError>;
}

impl WholeRecordFloatVacuumMigrationExt for EstateCoordinator {
    fn run_whole_record_float_vacuum_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<WholeRecordFloatVacuumMigrationReport, WholeRecordFloatVacuumMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let storage = self.migration_storage(handle).ok_or_else(|| {
            WholeRecordFloatVacuumMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            }
        })?;

        {
            if let Ok(Some(provisioned)) = self.provisioned_embedding_provider(handle) {
                if !provisioned.is_empty()
                    && provisioned != EstateCoordinator::ENCODER_PROVIDER_ID
                {
                    EstateFormatStore::new(Arc::clone(&storage))
                        .stamp(EstateFormatVersion::V1_7, now_millis)
                        .map_err(|e| WholeRecordFloatVacuumMigrationError::StampFailed {
                            reason: e.to_string(),
                        })?;
                    return Ok(WholeRecordFloatVacuumMigrationReport {
                        float_rows: 0,
                        graph_rows: 0,
                        claims_released: 0,
                        vacuumed: false,
                        format: EstateFormatVersion::V1_7,
                    });
                }
            }
        }

        let vacuum_err = |e: String| WholeRecordFloatVacuumMigrationError::VacuumFailed { reason: e };
        VectorStore::prepare_schema_ledger(storage.as_ref()).map_err(|e| vacuum_err(synapse_error_description(e)))?;
        persistence_kit_schema_migrations::migrate_schema(
            &*storage,
            &VectorStore::schema_declaration(),
            admission,
        )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => WholeRecordFloatVacuumMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => vacuum_err(error.to_string()),
        })?;
        VectorRepresentationClaims::prepare_schema_ledger(storage.as_ref())
            .map_err(|e| vacuum_err(synapse_error_description(e)))?;
        persistence_kit_schema_migrations::migrate_schema(
            &*storage,
            &VectorRepresentationClaims::schema_declaration(),
            admission,
        )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => WholeRecordFloatVacuumMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => vacuum_err(error.to_string()),
        })?;
        let vectors = VectorStore::shared_for(
            Arc::clone(&storage),
            VectorStore::default_sidecar_path(&storage),
        )
        .map_err(|e| vacuum_err(synapse_error_description(e)))?;
        crate::mark_vacuum_pending::record_pending(&storage, admission, "whole-record-vacuum", now_millis)
            .map_err(|error| match error {
                crate::VacuumPendingError::NotAdmitted(error) => WholeRecordFloatVacuumMigrationError::NotAdmitted(error),
                error => vacuum_err(error.to_string()),
            })?;
        let (float_rows, graph_rows) = vectors
            .reclaim_whole_record_float_rows()
            .map_err(|e| WholeRecordFloatVacuumMigrationError::VacuumFailed {
                reason: synapse_error_description(e),
            })?;

        let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
        let mut claims_released = 0usize;
        let held = claims.claims(CLAIMS_CONSUMER).map_err(|e| {
            WholeRecordFloatVacuumMigrationError::ClaimReleaseFailed {
                reason: synapse_error_description(e),
            }
        })?;
        for key in held.iter().filter(|key| key.vector_index == 1) {
            claims.release_claim(CLAIMS_CONSUMER, key).map_err(|e| {
                WholeRecordFloatVacuumMigrationError::ClaimReleaseFailed {
                    reason: synapse_error_description(e),
                }
            })?;
            claims_released += 1;
        }

        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(EstateFormatVersion::V1_7, now_millis)
            .map_err(|e| WholeRecordFloatVacuumMigrationError::StampFailed {
                reason: e.to_string(),
            })?;
        Ok(WholeRecordFloatVacuumMigrationReport {
            float_rows,
            graph_rows,
            claims_released,
            vacuumed: true,
            format: EstateFormatVersion::V1_7,
        })
    }
}
