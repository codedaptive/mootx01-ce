use convergence_kit_schema_migrations::upgrade_convergence_kit_schema;
use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::default_ensemble;
use corpus_kit_schema_migrations::upgrade_corpus_schema;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use persistence_kit::Storage;
use std::sync::Arc;

use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use crate::attach_sources::attach_sources;
use crate::run_compiled_chain::run_compiled_chain;
use crate::upgrade_components::{upgrade_components, validate_unrecorded_matrix};
use crate::{
    admit_migration_chain, upgrade_storage, AdmittedEstate, MigrationChainError,
    MigrationChainExt, MigrationChainReport, StampAdmission,
};

fn storage_for(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
) -> Result<Arc<dyn Storage>, MigrationChainError> {
    coordinator.migration_storage(handle).ok_or_else(|| {
        MigrationChainError::Storage("no storage registered for estate".to_string())
    })
}

impl MigrationChainExt for EstateCoordinator {
    fn continue_upgrade(
        &mut self,
        handle: &EstateHandle,
        admitted: AdmittedEstate,
        admission: Option<&SchemaUpgradeAdmission>,
        queue: &queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>,
        now_millis: i64,
        models: Vec<EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError> {
        require_schema_upgrade_admission(admission)?;
        let storage = storage_for(self, handle)?;
        let adopt_matrix = admitted.format() >= EstateFormatVersion::V1_10
            && validate_unrecorded_matrix(storage.as_ref())?;
        let report = match admitted.admission {
            StampAdmission::Current => MigrationChainReport::default(),
            StampAdmission::Historical { found } => {
                run_compiled_chain(self, handle, admission, now_millis, models, found)?
            }
        };
        upgrade_components(storage.as_ref(), admission, adopt_matrix)?;
        upgrade_corpus_schema(Arc::clone(&storage), admission, queue, &default_ensemble(), now_millis)
            .map_err(|error| MigrationChainError::Storage(format!("CorpusKit migration: {error}")))?;
        upgrade_convergence_kit_schema(storage.as_ref(), admission).map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => MigrationChainError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => {
                MigrationChainError::Storage(format!("ConvergenceKit schema: {error}"))
            }
        })?;
        if let StampAdmission::Historical { .. } = admitted.admission {
            attach_sources(storage.as_ref())?;
            self.rebuild_pending_roots(handle, now_millis)
                .map_err(|e| MigrationChainError::Storage(format!("root rebuild: {e}")))?;
        }
        Ok(report)
    }

    fn run_migration_chain(
        &mut self,
        handle: &EstateHandle,
        _now_millis: i64,
        _models: Vec<EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError> {
        let storage = storage_for(self, handle)?;
        admit_migration_chain(storage.as_ref(), false)?;
        attach_sources(storage.as_ref())?;
        Ok(MigrationChainReport::default())
    }

    fn upgrade_estate(
        &mut self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        queue: &queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>,
        now_millis: i64,
        models: Vec<EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError> {
        require_schema_upgrade_admission(admission)?;
        let admitted = upgrade_storage(&storage_for(self, handle)?, admission)?;
        self.continue_upgrade(handle, admitted, admission, queue, now_millis, models)
    }

    fn create_current_layout(
        &mut self,
        handle: &EstateHandle,
        new_database: genius_locus_kit::NewEstateDatabase,
        now_millis: i64,
    ) -> Result<MigrationChainReport, MigrationChainError> {
        let storage = storage_for(self, handle)?;
        let format_store = EstateFormatStore::new(Arc::clone(&storage));
        if let Some(found) = format_store.read_if_present()? {
            return Err(MigrationChainError::NotNewDatabase { found });
        }
        if !new_database.is_for(storage.as_ref())? {
            return Err(MigrationChainError::TokenForAnotherDatabase);
        }
        genius_locus_kit::hydration::open_estate_layout(storage.as_ref())
            .map_err(|e| MigrationChainError::Storage(format!("fresh estate layout: {e}")))?;
        format_store.stamp(EstateFormatVersion::CURRENT, now_millis)?;
        Ok(MigrationChainReport::default())
    }
}
