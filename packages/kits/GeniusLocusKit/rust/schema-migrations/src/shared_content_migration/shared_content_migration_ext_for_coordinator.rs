// The coordinator's implementation of the shared-content migration, with the
// circuit-breaker constants and the fault seam only it reads. Held whole past 150
// lines: one trait impl is one block, and `run_shared_content_migration` is one function.

use corpus_kit::content::CorpusContentSource;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::{
    BasisStore, CorpusContentConfiguration, CorpusContentEngine, CorpusIndexStateStore,
    CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use genius_locus_kit::coordinator::{EstateCoordinator, GeniusLocusKitError};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::LocusDrawerContentSource;
use persistence_kit::Storage;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use synapsekit::{VectorExactKey, VectorRepresentationClaims, VectorStore};

use super::clear_legacy_removed_sources::clear_legacy_removed_sources;
use super::legacy_inventory::{legacy_chunk_ids, legacy_source_ids, legacy_vector_keys};
use super::protected_baseline::protected_baseline;
use super::rebuild_resume_index::rebuild_resume_index;
use super::report_for::report_for;
use super::retirement_declaration::retirement_declaration;
use super::stamp_hop_target_if_below::stamp_hop_target_if_below;
use super::state_token::state_token;
use crate::synapse_error_description::synapse_error_description;
use super::verify::verify;
use crate::{admit_stamp, MigrationChainError};
use super::{
    detect_legacy_layout, CircuitBreakerState, SharedContentMigrationError, SharedContentMigrationExt,
    SharedContentMigrationRecord, SharedContentMigrationReport, SharedContentMigrationState,
    SharedContentMigrationStore, SharedContentReclaimStatus, SharedContentTrainingCapacity,
};

/// Number of consecutive identical failures required to park the migration.
const CIRCUIT_BREAKER_THRESHOLD: usize = 3;

/// Migration implementation version token. Update when a code change is
/// expected to resolve a class of parked failures; a mismatch between the
/// stored token and this constant causes an auto-clear on the next run.
///
/// **Bump this in the same commit as any change to migration behavior.** A
/// token that does not move with the code it describes withholds the fix from
/// every estate already parked under the old token.
const MIGRATION_VERSION: &str = "mxe-bb-4";

fn check_shared_content_fault(
    coordinator: &mut EstateCoordinator,
    after: SharedContentMigrationState,
) -> Result<(), SharedContentMigrationError> {
    if coordinator.migration_fault_token() == Some(state_token(after)) {
        coordinator.set_migration_fault_token(None);
        return Err(SharedContentMigrationError::InjectedFault { after });
    }
    Ok(())
}

impl SharedContentMigrationExt for EstateCoordinator {
    /// Install the fault-injection seam (test-only; single-use).
    fn set_shared_content_fault(&mut self, state: Option<SharedContentMigrationState>) {
        self.set_migration_fault_token(state.map(|value| state_token(value).to_string()));
    }

    fn shared_content_lane_must_stay_dark(
        storage: &Arc<dyn Storage>,
        admission: Option<&SchemaUpgradeAdmission>,
        wired_fingerprint: Option<&str>,
    ) -> Result<bool, SharedContentMigrationError> {
        require_schema_upgrade_admission(admission).map_err(SharedContentMigrationError::NotAdmitted)?;
        if persistence_kit_schema_migrations::migrate_schema(
            storage.as_ref(),
            &SharedContentMigrationStore::schema_declaration(),
            admission,
        )
        .is_err()
        {
            return Ok(true);
        }
        Ok(match SharedContentMigrationStore::new(Arc::clone(storage)).load() {
            Ok(Some(record)) => {
                record.state < SharedContentMigrationState::Verified
                    || wired_fingerprint
                        .is_some_and(|wired| record.ensemble_fingerprint.as_deref() != Some(wired))
            }
            Ok(None) => match EstateFormatStore::new(Arc::clone(storage)).read_if_present() {
                Ok(Some(EstateFormatVersion::CURRENT)) => false,
                Ok(_) => match detect_legacy_layout(storage) {
                    Ok(layout) => layout.is_some(),
                    Err(_) => true,
                },
                Err(_) => true,
            },
            Err(_) => true,
        })
    }

    /// The migration record's current state (None when no record exists).
    fn shared_content_migration_state(
        &self,
        handle: &EstateHandle,
    ) -> Option<SharedContentMigrationState> {
        let storage = self.migration_storage(handle)?;
        SharedContentMigrationStore::new(Arc::clone(&storage))
            .load()
            .ok()
            .flatten()
            .map(|r| r.state)
    }

    fn complete_shared_content_reclaim(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<Option<persistence_kit::maintenance::MaintenanceReport>, SharedContentMigrationError>
    {
        require_schema_upgrade_admission(admission).map_err(SharedContentMigrationError::NotAdmitted)?;
        let Some(storage) = self.migration_storage(handle) else {
            return Ok(None);
        };
        let failed = |error: persistence_kit::StorageError| SharedContentMigrationError::StorageFailure {
            state: SharedContentMigrationState::Discovered,
            reason: error.to_string(),
        };
        let schema = SharedContentMigrationStore::schema_declaration();
        if storage.current_schema_version_for(&schema.kit_id).map_err(failed)? == 0 {
            return Ok(None);
        }
        storage.open_existing(&schema).map_err(failed)?;
        let store = SharedContentMigrationStore::new(Arc::clone(&storage));
        let Some(mut record) = store.load()? else {
            return Ok(None);
        };
        if record.state != SharedContentMigrationState::ReclaimPending {
            return Ok(None);
        }
        if record.legacy_chunk_count.is_none() {
            record.legacy_chunk_count = Some(record.legacy_chunk_ids.len());
        }
        if record.legacy_vector_key_count.is_none() {
            record.legacy_vector_key_count = Some(record.legacy_vector_keys.len());
        }
        record.legacy_chunk_ids = vec![];
        record.legacy_vector_keys = vec![];
        record.protected_baseline = BTreeMap::new();
        store.save(&record, now_millis)?;
        let report = storage.perform_maintenance(None, None).map_err(|e| {
            SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::ReclaimPending,
                reason: e.to_string(),
            }
        })?;
        record.reclaimed_bytes = Some(report.reclaimed_bytes);
        record.state = SharedContentMigrationState::Complete;
        store.save(&record, now_millis)?;
        Ok(Some(report))
    }

    /// Migration/reclaim status for the estate status/admin surface: the
    /// persisted state and estimates plus the LIVE reclaimable-bytes figure
    /// from the storage maintenance surface. Read-only; safe to poll.
    fn shared_content_reclaim_status(&self, handle: &EstateHandle) -> SharedContentReclaimStatus {
        let Some(storage) = self.migration_storage(handle) else {
            return SharedContentReclaimStatus {
                state: None,
                estimated_reclaimable_bytes: None,
                reclaimed_bytes: None,
                live_reclaimable_bytes: None,
            };
        };
        let record = SharedContentMigrationStore::new(Arc::clone(&storage))
            .load()
            .ok()
            .flatten();
        let live = storage.estimated_reclaimable_bytes().ok();
        SharedContentReclaimStatus {
            state: record.as_ref().map(|r| r.state),
            estimated_reclaimable_bytes: record
                .as_ref()
                .and_then(|r| r.estimated_reclaimable_bytes),
            reclaimed_bytes: record.as_ref().and_then(|r| r.reclaimed_bytes),
            live_reclaimable_bytes: live,
        }
    }

    fn run_shared_content_migration(
        &mut self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
        models: Vec<EmbeddingModelConfig>,
    ) -> Result<SharedContentMigrationReport, SharedContentMigrationError> {
        require_schema_upgrade_admission(admission).map_err(SharedContentMigrationError::NotAdmitted)?;
        let wired_fingerprint = CorpusContentEngine::configuration_fingerprint_for(
            CorpusOperatingMode::Attached,
            &models,
        );
        let storage =
            self.migration_storage(handle)
                .ok_or(SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::Discovered,
                    reason: "no storage registered for estate".to_string(),
                })?;
        let estate = self
            .estate_for(handle)
            .map_err(
                |e: GeniusLocusKitError| SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::Discovered,
                    reason: e.to_string(),
                },
            )?
            .clone();
        let found_format = EstateFormatStore::new(Arc::clone(&storage))
            .read_if_present()
            .map_err(|error| SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::Discovered,
                reason: format!("estate-format read: {error}"),
            })?;
        if let Some(found) = found_format {
            admit_stamp(Some(found), Some(EstateFormatVersion::V1_0), true, true).map_err(|error| match error {
                MigrationChainError::UnsupportedFuture { found, current } => {
                    SharedContentMigrationError::UnsupportedFuture { found, current }
                }
                MigrationChainError::BelowCompiledFloor { found, floor } => {
                    SharedContentMigrationError::BelowCompiledFloor { found, floor }
                }
                other => SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::Discovered,
                    reason: other.to_string(),
                },
            })?;
        }
        let source = LocusDrawerContentSource::new(estate);
        persistence_kit_schema_migrations::migrate_schema(
            &*storage,
            &SharedContentMigrationStore::schema_declaration(),
            admission,
        )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::Discovered,
                reason: error.to_string(),
            },
        })?;
        let store = SharedContentMigrationStore::new(Arc::clone(&storage));

        let mut record = match store.load()? {
            Some(existing) => existing,
            None => {
                if found_format == Some(EstateFormatVersion::CURRENT) {
                    return Ok(report_for(&SharedContentMigrationRecord {
                        state: SharedContentMigrationState::Complete,
                        detected_layout: "current".to_string(),
                        legacy_chunk_ids: vec![],
                        legacy_vector_keys: vec![],
                        protected_baseline: BTreeMap::new(),
                        rebuild_cursor: None,
                        rebuilt_content_count: 0,
                        estimated_reclaimable_bytes: None,
                        reclaimed_bytes: None,
                        legacy_chunk_count: None,
                        legacy_vector_key_count: None,
                        ensemble_fingerprint: Some(wired_fingerprint.clone()),
                        provider_generations: None,
                        circuit_breaker: None,
                    }));
                }
                let layout = detect_legacy_layout(&storage)?;
                let record = SharedContentMigrationRecord {
                    state: SharedContentMigrationState::Discovered,
                    detected_layout: layout.clone().unwrap_or_else(|| "fresh".to_string()),
                    legacy_chunk_ids: vec![],
                    legacy_vector_keys: vec![],
                    protected_baseline: BTreeMap::new(),
                    rebuild_cursor: None,
                    rebuilt_content_count: 0,
                    estimated_reclaimable_bytes: None,
                    reclaimed_bytes: None,
                    legacy_chunk_count: None,
                    legacy_vector_key_count: None,
                    ensemble_fingerprint: None,
                    provider_generations: None,
                    circuit_breaker: None,
                };
                if layout.is_none() {
                    stamp_hop_target_if_below(
                        &storage,
                        found_format,
                        now_millis,
                        SharedContentMigrationState::Discovered,
                    )?;
                    let mut complete = record;
                    complete.state = SharedContentMigrationState::Complete;
                    complete.ensemble_fingerprint = Some(wired_fingerprint.clone());
                    return Ok(report_for(&complete));
                }
                store.save(&record, now_millis)?;
                check_shared_content_fault(self, record.state)?;
                record
            }
        };
        if let Some(ref cb) = record.circuit_breaker {
            if cb.parked_at.is_some() {
                if cb.parked_under_migration_version.as_deref() == Some(MIGRATION_VERSION) {
                    return Err(SharedContentMigrationError::MigrationParked {
                        at_state: cb.last_failure_state.unwrap_or(record.state),
                        failure_count: cb.failure_count,
                        error: cb
                            .last_failure_error
                            .clone()
                            .unwrap_or_else(|| "(unknown)".to_string()),
                        parked_at: cb.parked_at.clone().unwrap_or_default(),
                    });
                }
                eprintln!(
                    "shared-content migration auto-clearing park (version changed from {:?} to {})",
                    cb.parked_under_migration_version, MIGRATION_VERSION
                );
                record.circuit_breaker = None;
                store.save(&record, now_millis)?;
            }
        }

        if record.state == SharedContentMigrationState::Complete {
            if record.ensemble_fingerprint.as_deref() == Some(wired_fingerprint.as_str()) {
                stamp_hop_target_if_below(
                    &storage,
                    found_format,
                    now_millis,
                    SharedContentMigrationState::Complete,
                )?;
                return Ok(report_for(&record));
            }
            eprintln!(
                "shared-content upgrade: recorded ensemble {:?} != wired {wired_fingerprint} — entering provider upgrade",
                record.ensemble_fingerprint
            );
            record.state = SharedContentMigrationState::DrawerIndexRebuilt;
            store.save(&record, now_millis)?;
        }

        let has_trainable_provider = models.iter().any(|model| model.is_trainable());
        let mut models_opt = Some(models);
        let result: Result<SharedContentMigrationReport, SharedContentMigrationError> = (|| {
        if record.state < SharedContentMigrationState::CanonicalValidated {
            let source_ids = legacy_source_ids(&storage)?;
            let mut orphans: Vec<String> = Vec::new();
            for id in &source_ids {
                let resolved =
                    source
                        .record(id)
                        .map_err(|e| SharedContentMigrationError::StorageFailure {
                            state: SharedContentMigrationState::CanonicalValidated,
                            reason: e.to_string(),
                        })?;
                if resolved.is_none() {
                    orphans.push(id.clone());
                }
            }
            if !orphans.is_empty() {
                orphans.sort();
                return Err(SharedContentMigrationError::OrphanedLegacySources {
                    ids: orphans,
                    state: SharedContentMigrationState::CanonicalValidated,
                });
            }
            record.state = SharedContentMigrationState::CanonicalValidated;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::LegacyInventoryCaptured {
            let chunk_ids = legacy_chunk_ids(&storage)?;
            let chunk_set: BTreeSet<String> = chunk_ids.iter().cloned().collect();
            record.legacy_vector_keys = legacy_vector_keys(&storage, &chunk_set)?;
            record.legacy_chunk_ids = chunk_ids;
            record.protected_baseline = protected_baseline(
                &storage,
                admission,
                &record.legacy_vector_keys.iter().cloned().collect(),
            )?;
            record.state = SharedContentMigrationState::LegacyInventoryCaptured;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state == SharedContentMigrationState::LegacyInventoryCaptured
            && has_trainable_provider
        {
            let content_count = source
                .active_content_ids()
                .map_err(|error| SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::LegacyInventoryCaptured,
                    reason: format!("capacity content census: {error}"),
                })?
                .len();
            SharedContentTrainingCapacity::require(content_count)?;
        }

        if record.state < SharedContentMigrationState::LegacyDerivedCleared {
            let vector_store = VectorStore::shared_for(
                Arc::clone(&storage),
                VectorStore::default_sidecar_path(&storage),
            )
            .map_err(|e| SharedContentMigrationError::StorageFailure {
                state: record.state,
                reason: format!("shared VectorStore lookup: {}", synapse_error_description(e)),
            })?;
            let mut exact: Vec<VectorExactKey> = Vec::new();
            for encoded in &record.legacy_vector_keys {
                let parts: Vec<&str> = encoded.split('|').collect();
                if parts.len() == 3 {
                    if let Ok(index) = parts[1].parse::<u32>() {
                        exact.push(VectorExactKey::new(parts[0], index, parts[2]));
                    }
                }
            }
            vector_store.delete_vectors(&exact).map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::LegacyDerivedCleared,
                    reason: synapse_error_description(e),
                }
            })?;
            let clear_failure =
                |operation: &str, error: String| SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::LegacyDerivedCleared,
                    reason: format!("{operation}: {error}"),
                };
            let iix = corpus_kit::InvertedIndexStore::open_for_storage(&storage)
                .map_err(|error| clear_failure("open inverted index", error.to_string()))?;
            iix.clear_all()
                .map_err(|error| clear_failure("clear inverted index", error.to_string()))?;
            persistence_kit_schema_migrations::migrate_schema(
                &*storage,
                &BasisStore::schema_declaration(),
                admission,
            )
            .map_err(|error| match error {
                SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                SchemaMigrationError::Storage(error) => clear_failure("open basis schema", error.to_string()),
            })?;
            BasisStore::new(Arc::clone(&storage))
                .delete_all()
                .map_err(|error| clear_failure("clear provider bases", error.to_string()))?;
            persistence_kit_schema_migrations::migrate_schema(
                &*storage,
                &CorpusProviderCountsStore::schema_declaration(),
                admission,
            )
            .map_err(|error| match error {
                SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                SchemaMigrationError::Storage(error) => clear_failure("open counts schema", error.to_string()),
            })?;
            CorpusProviderCountsStore::new(Arc::clone(&storage))
                .delete_all()
                .map_err(|error| clear_failure("clear provider counts", error.to_string()))?;
            persistence_kit_schema_migrations::migrate_schema(
                &*storage,
                &CorpusIndexStateStore::schema_declaration(),
                admission,
            )
            .map_err(|error| match error {
                SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                SchemaMigrationError::Storage(error) => clear_failure("open index-state schema", error.to_string()),
            })?;
            CorpusIndexStateStore::new(Arc::clone(&storage))
                .clear_all()
                .map_err(|error| clear_failure("clear index state", error.to_string()))?;
            record.state = SharedContentMigrationState::LegacyDerivedCleared;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::LegacySchemaRetired {
            clear_legacy_removed_sources(&storage, record.state)?;
            persistence_kit_schema_migrations::migrate_schema(&*storage, &retirement_declaration(), admission)
                .map_err(|error| match error {
                    SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                    SchemaMigrationError::Storage(error) => SharedContentMigrationError::StorageFailure {
                        state: SharedContentMigrationState::LegacySchemaRetired,
                        reason: error.to_string(),
                    },
                })?;
            let attached = corpus_kit::attached_component_declarations()
                .into_iter()
                .chain(std::iter::once(corpus_kit::attached_declaration()));
            for schema in attached {
                persistence_kit_schema_migrations::migrate_schema(&*storage, &schema, admission).map_err(
                    |error| match error {
                        SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                        SchemaMigrationError::Storage(error) => SharedContentMigrationError::StorageFailure {
                            state: SharedContentMigrationState::LegacySchemaRetired,
                            reason: format!("install attached Corpus schema {}: {error}", schema.kit_id),
                        },
                    },
                )?;
            }
            persistence_kit_schema_migrations::migrate_schema(
                &*storage,
                &VectorRepresentationClaims::schema_declaration(),
                admission,
            )
            .map_err(|error| match error {
                SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
                SchemaMigrationError::Storage(error) => SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::LegacySchemaRetired,
                    reason: format!("install representation-claims schema: {error}"),
                },
            })?;
            record.state = SharedContentMigrationState::LegacySchemaRetired;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        let engine: Option<Arc<CorpusContentEngine>> =
            if record.state < SharedContentMigrationState::Verified {
                let built = match self.migration_registered_corpus(handle) {
                    Some(registered) => registered,
                    None => Arc::new(
                        CorpusContentEngine::open(
                            Arc::clone(&storage),
                            CorpusContentConfiguration::new(
                                CorpusOperatingMode::Attached,
                                CorpusIndexUnitPolicy::WholeContent,
                            )
                            .map_err(|e| {
                                SharedContentMigrationError::StorageFailure {
                                    state: SharedContentMigrationState::DrawerIndexRebuilt,
                                    reason: e.to_string(),
                                }
                            })?,
                            Arc::new(LocusDrawerContentSource::new(
                                self.estate_for(handle)
                                    .map_err(|e| SharedContentMigrationError::StorageFailure {
                                        state: SharedContentMigrationState::DrawerIndexRebuilt,
                                        reason: e.to_string(),
                                    })?
                                    .clone(),
                            )),
                            models_opt.take().expect("models consumed once by closure"),
                        )
                        .map_err(|e| {
                            SharedContentMigrationError::StorageFailure {
                                state: SharedContentMigrationState::DrawerIndexRebuilt,
                                reason: e.to_string(),
                            }
                        })?,
                    ),
                };
                Some(built)
            } else {
                None
            };

        if record.state < SharedContentMigrationState::DrawerIndexRebuilt {
            let engine = engine.as_ref().expect("engine exists below Verified");
            let all_ids = source.active_content_ids().map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::DrawerIndexRebuilt,
                    reason: e.to_string(),
                }
            })?;
            let cursor_position = rebuild_resume_index(&all_ids, record.rebuild_cursor.as_deref());
            let resume_from = cursor_position.unwrap_or(0);
            let deferred_vs = engine.shared_vector_store();
            deferred_vs.begin_deferred_index().map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::DrawerIndexRebuilt,
                    reason: format!("begin_deferred_index: {}", synapse_error_description(e)),
                }
            })?;
            let mut processed = record.rebuilt_content_count;
            if cursor_position.is_none() {
                eprintln!(
                    "shared-content migration: rebuild cursor not in the active list — rewalking from the start"
                );
                processed = 0;
            }
            for batch in all_ids[resume_from..].chunks(500) {
                engine
                    .index_content_structural_batch(batch, now_millis)
                    .map_err(|e| SharedContentMigrationError::StorageFailure {
                        state: SharedContentMigrationState::DrawerIndexRebuilt,
                        reason: e.to_string(),
                    })?;
                processed += batch.len();
                record.rebuild_cursor = batch.last().cloned();
                record.rebuilt_content_count = processed;
                store.save(&record, now_millis)?;
            }
            for batch in all_ids[..resume_from].chunks(500) {
                engine
                    .index_content_structural_batch(batch, now_millis)
                    .map_err(|e| SharedContentMigrationError::StorageFailure {
                        state: SharedContentMigrationState::DrawerIndexRebuilt,
                        reason: e.to_string(),
                    })?;
            }
            deferred_vs.publish_resident_index().map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::DrawerIndexRebuilt,
                    reason: format!("publish_resident_index: {}", synapse_error_description(e)),
                }
            })?;
            record.rebuild_cursor = all_ids.last().cloned();
            record.rebuilt_content_count = all_ids.len();
            record.state = SharedContentMigrationState::DrawerIndexRebuilt;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::BasesTrained {
            let engine = engine.as_ref().expect("engine exists below Verified");
            engine
                .train_trainable_slots(now_millis, false)
                .map_err(|e| SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::BasesTrained,
                    reason: e.to_string(),
                })?;
            record.provider_generations = Some(engine.provider_generations().into_iter().collect());
            record.state = SharedContentMigrationState::BasesTrained;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::ProvidersCovered {
            let engine = engine.as_ref().expect("engine exists below Verified");
            record.provider_generations = Some(engine.provider_generations().into_iter().collect());
            let deferred_vs = engine.shared_vector_store();
            deferred_vs.begin_deferred_index().map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::ProvidersCovered,
                    reason: format!("begin_deferred_index: {}", synapse_error_description(e)),
                }
            })?;
            engine
                .backfill_provider_coverage(now_millis, 500)
                .map_err(|e| SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::ProvidersCovered,
                    reason: e.to_string(),
                })?;
            deferred_vs.publish_resident_index().map_err(|e| {
                SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::ProvidersCovered,
                    reason: format!("publish_resident_index: {}", synapse_error_description(e)),
                }
            })?;
            record.state = SharedContentMigrationState::ProvidersCovered;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::Verified {
            let engine_ref = engine.as_ref().expect("engine exists below Verified");
            verify(&record, &storage, admission, &source, engine_ref)?;
            record.ensemble_fingerprint = Some(engine_ref.configuration_fingerprint());
            record.state = SharedContentMigrationState::Verified;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        if record.state < SharedContentMigrationState::ReclaimPending {
            record.estimated_reclaimable_bytes =
                Some(storage.estimated_reclaimable_bytes().map_err(|error| {
                    SharedContentMigrationError::StorageFailure {
                        state: SharedContentMigrationState::Verified,
                        reason: format!("estimate reclaimable bytes: {error}"),
                    }
                })?);
            record.state = SharedContentMigrationState::ReclaimPending;
            store.save(&record, now_millis)?;
            check_shared_content_fault(self, record.state)?;
        }

        stamp_hop_target_if_below(&storage, found_format, now_millis, record.state)?;

        Ok(report_for(&record))
        })();
        match result {
            Ok(report) => {
                if record.circuit_breaker.is_some() {
                    record.circuit_breaker = None;
                    let _ = store.save(&record, now_millis);
                }
                Ok(report)
            }
            Err(error) => {
                let error_desc = error.brief_description();
                let failing_state = record.state;
                let mut cb = record.circuit_breaker.take().unwrap_or(CircuitBreakerState {
                    failure_count: 0,
                    last_failure_state: None,
                    last_failure_error: None,
                    parked_at: None,
                    parked_under_migration_version: None,
                });
                if cb.last_failure_state == Some(failing_state)
                    && cb.last_failure_error.as_deref() == Some(error_desc.as_str())
                {
                    cb.failure_count += 1;
                } else {
                    cb.failure_count = 1;
                    cb.last_failure_error = Some(error_desc.clone());
                    cb.last_failure_state = Some(failing_state);
                }
                if cb.failure_count >= CIRCUIT_BREAKER_THRESHOLD {
                    cb.parked_at = Some(format!("unix-ms:{now_millis}"));
                    cb.parked_under_migration_version = Some(MIGRATION_VERSION.to_string());
                    eprintln!(
                        "shared-content migration parked after {} identical failures \
                         at {:?}: {}",
                        cb.failure_count, failing_state, error_desc
                    );
                }
                record.circuit_breaker = Some(cb);
                let _ = store.save(&record, now_millis);
                Err(error)
            }
        }
    }

    fn clear_parked_shared_content_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), SharedContentMigrationError> {
        require_schema_upgrade_admission(admission).map_err(SharedContentMigrationError::NotAdmitted)?;
        let Some(storage) = self.migration_storage(handle) else {
            return Ok(());
        };
        persistence_kit_schema_migrations::migrate_schema(
            &*storage,
            &SharedContentMigrationStore::schema_declaration(),
            admission,
        )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => SharedContentMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::Discovered,
                reason: error.to_string(),
            },
        })?;
        let store = SharedContentMigrationStore::new(Arc::clone(&storage));
        let Some(mut record) = store.load()? else {
            return Ok(());
        };
        if record.circuit_breaker.as_ref().and_then(|cb| cb.parked_at.as_ref()).is_none() {
            return Ok(());
        }
        record.circuit_breaker = None;
        store.save(&record, now_millis)?;
        Ok(())
    }

    fn shared_content_migration_is_parked(&self, handle: &EstateHandle) -> bool {
        let Some(storage) = self.migration_storage(handle) else {
            return false;
        };
        let Ok(Some(record)) = SharedContentMigrationStore::new(Arc::clone(&storage)).load()
        else {
            return false;
        };
        let Some(cb) = &record.circuit_breaker else {
            return false;
        };
        cb.parked_at.is_some()
            && cb.parked_under_migration_version.as_deref() == Some(MIGRATION_VERSION)
    }
}
