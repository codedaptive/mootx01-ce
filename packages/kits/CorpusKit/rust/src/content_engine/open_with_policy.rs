use super::*;
use super::engine_declarations::engine_declarations;
use super::engine_former_ids::engine_former_ids;
use crate::open_current_schemas::open_current_schemas;
use persistence_kit::StorageError;

impl CorpusContentEngine {
    pub(super) fn open_with_policy(
        storage: Arc<dyn Storage>,
        configuration: CorpusContentConfiguration,
        source: Arc<dyn CorpusContentSource>,
        models: Vec<EmbeddingModelConfig>,
        readonly: bool,
    ) -> CorpusKitResult<Self> {
        if models.is_empty() {
            return Err(CorpusKitError::InvalidConfiguration(
                "CorpusContentEngine requires at least one embedding model".into(),
            ));
        }
        if readonly {
            for declaration in engine_declarations(&configuration) {
                storage.open_existing(&declaration).map_err(|e| match e {
                    StorageError::FrozenSchemaRequiresMigration { stored_version, declared_version, .. } => {
                        CorpusKitError::MigrationRequired { stored: stored_version, required: declared_version }
                    }
                    other => CorpusKitError::StoreUnavailable(format!(
                        "read-only corpus open requires the existing {} schema {}: {other:?}: run `mootx01 upgrade`",
                        declaration.kit_id, declaration.version
                    )),
                })?;
            }
            #[cfg(feature = "standalone-passages")]
            if configuration.mode() == CorpusOperatingMode::Standalone {
                use crate::index_configuration_store::{CorpusIndexConfigurationStore, policy_fingerprint};
                let existing = CorpusIndexConfigurationStore::new(Arc::clone(&storage)).fingerprint()?;
                if existing.as_deref() != Some(policy_fingerprint(configuration.index_unit()).as_str()) {
                    return Err(CorpusKitError::InvalidConfiguration(
                        "read-only corpus open requires an existing matching index policy".into(),
                    ));
                }
            }
        } else {
            open_current_schemas(
                storage.as_ref(),
                &engine_declarations(&configuration),
                &engine_former_ids(),
            )?;
            #[cfg(feature = "standalone-passages")]
            if configuration.mode() == CorpusOperatingMode::Standalone {
                crate::index_configuration_store::CorpusIndexConfigurationStore::new(Arc::clone(
                    &storage,
                ))
                .bind(configuration.index_unit())?;
            }
        }
        let inverted_index = if readonly {
            InvertedIndexStore::open_readonly_for_storage(&storage)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?
        } else {
            InvertedIndexStore::shared_for(&storage)
        };
        let vector_store = VectorStore::shared_for(
            Arc::clone(&storage),
            VectorStore::default_sidecar_path(&storage),
        )
        .map_err(crate::error::shared_store_open_error)?;
        let basis_store = BasisStore::new(Arc::clone(&storage));
        let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
        let index_state = CorpusIndexStateStore::new(Arc::clone(&storage));
        // Read the global basis-generation counter into the in-memory cache. A
        // missing singleton row reads as 0, the default the per-row bitmap field carries.
        let initial_basis_generation = index_state.basis_generation().unwrap_or(0);
        let coverage_store =
            crate::provider_coverage_store::CorpusProviderCoverageStore::new(Arc::clone(&storage));
        let provider_configuration_store =
            crate::provider_configuration_store::CorpusProviderConfigurationStore::new(Arc::clone(
                &storage,
            ));
        let claims = VectorRepresentationClaims::new(Arc::clone(&storage));

        let mut slots = Vec::with_capacity(models.len());
        for model in models {
            slots.push(Corpus::build_slot(model, &basis_store, &counts_store)?);
        }

        let estate_clocks = crate::estate_clock::EstateClocks::shared(&storage)?;
        let engine = CorpusContentEngine {
            estate_clocks,
            storage,
            configuration,
            source,
            inverted_index,
            rebuild_duty: Mutex::new(None),
            vector_store,
            basis_store,
            counts_store,
            index_state,
            coverage_store,
            provider_configuration_store,
            claims,
            slots,
            queue_state: Mutex::new(None),
            #[cfg(any(test, feature = "test-seams"))]
            lease_trace: Arc::default(),
            drain_progress: AtomicU64::new(0),
            drain_busy_failure: AtomicU64::new(0),
            counts_reload_required: AtomicBool::new(false),
            #[cfg(feature = "test-seams")]
            bm25_query_invocation_count: std::sync::atomic::AtomicUsize::new(0),
            counts_commit_lock: Mutex::new(()),
            reindex_pass: Mutex::new(()),
            #[cfg(feature = "test-seams")]
            reindex_pass_waiters: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(feature = "test-seams")]
            reindex_pass_tries: std::sync::atomic::AtomicUsize::new(0),
            on_encoded: Mutex::new(None),
            // Sanctioned outermost real-clock default; tests inject with `with_drain_clock`.
            claim_gate: None,
            drain_clock: Arc::new(SystemTime::now),
            encode_speed: Mutex::new(EncodeSpeed::Foreground),
            ingest_failure_hook: Mutex::new(None),
            blocked_content: Mutex::new(HashMap::new()),
            forced_float_error: Mutex::new(None),
            #[cfg(feature = "canonical-test-seams")]
            forced_float_provider_opt_out: AtomicBool::new(false),
            train_fault_after_model: Mutex::new(None),
            train_fault_before_commit_model: Mutex::new(None),
            #[cfg(feature = "test-seams")]
            reindex_kill_before_publish: AtomicBool::new(false),
            #[cfg(feature = "test-seams")]
            reindex_killed: AtomicBool::new(false),
            #[cfg(feature = "test-seams")]
            before_reindex_publish: Mutex::new(None),
            #[cfg(feature = "test-seams")]
            before_settle_gate: Mutex::new(None),
            #[cfg(feature = "test-seams")]
            publish_busy_refusals: AtomicU64::new(0),
            backfill_fault_hook: Mutex::new(None),
            current_basis_generation: AtomicI64::new(initial_basis_generation),
            reembed_chunk_size: AtomicUsize::new(DEFAULT_REEMBED_CHUNK_SIZE),
            batch_embed_nanos: AtomicU64::new(0),
            batch_write_nanos: AtomicU64::new(0),
            training_path_decisions: Mutex::new(BTreeMap::new()),
        };
        // Rehydrate the base snapshot plus crash-durable reference deltas.
        engine.reload_counts_from_storage()?;
        Ok(engine)
    }
}
