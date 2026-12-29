use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{run_geometry_normalization, upgrade_storage, MigrationChainExt};
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use uuid::Uuid;

use super::estate_queue::estate_queue;
use super::schema_step_recorder::{self, SchemaStepOperation};
use super::StepCause;

pub(super) fn continue_estate_upgrade(
    estate: &Path,
    admission: &SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<Vec<String>, StepCause> {
    let admitting = open_estate_storage(estate)?;
    let admitted = upgrade_storage(&admitting, Some(admission)).map_err(|e| {
        StepCause::owner_display(e).context("GeniusLocusKitMigrations upgrade_storage: estate admission")
    });
    let released = admitting.close()
        .map_err(|e| StepCause::owner_display(e).context("PersistenceKit Storage::close: estate admission storage close"));
    let admitted = admitted.and_then(|admitted| released.map(|()| admitted))?;
    run_geometry_normalization(estate, Some(admission)).map_err(|e| {
        StepCause::owner_display(e)
            .context("GeniusLocusKitMigrations run_geometry_normalization: geometry normalization")
    })?;
    let storage = open_estate_storage(estate)?;
    let store = SqliteDrawerStore::from_storage(Arc::clone(&storage), now_ms, None, false)
        .map_err(|e| StepCause::owner_display(e).context("LocusKit SqliteDrawerStore::from_storage: estate store open"))?;
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(Arc::new(store), OwnerCredentials::new("aria-mcp-default"), 0, 100)
        .map_err(|e| StepCause::owner_display(e).context("GeniusLocusKit EstateCoordinator::open: estate open"))?;
    let report = estate_queue(storage.configuration(), admission).and_then(|queue| {
        schema_step_recorder::record(SchemaStepOperation::MigrationChain);
        coordinator
            .continue_upgrade(
                &handle, admitted, Some(admission), &queue, now_ms, corpus_kit_providers::default_ensemble())
            .map_err(|e| {
                StepCause::owner_display(e).context("GeniusLocusKitMigrations continue_upgrade: estate migration chain")
            })
    });
    let closed = coordinator.close(&handle)
        .map_err(|e| StepCause::owner_display(e).context("GeniusLocusKit EstateCoordinator::close: estate close"));
    report.and_then(|report| closed.map(|()| report.grant_unreadable_ids))
}

fn open_estate_storage(estate: &Path) -> Result<Arc<dyn Storage>, StepCause> {
    let configuration = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: estate.display().to_string(), busy_timeout_secs: 5.0 },
    );
    Ok(Arc::new(SqliteStorage::new(configuration)
        .map_err(|e| StepCause::owner_display(e).context("PersistenceKit SqliteStorage::new: estate storage open"))?))
}
