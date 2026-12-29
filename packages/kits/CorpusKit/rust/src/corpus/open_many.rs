// open_many.rs: `Corpus::open_many`, the N-provider constructor.

use super::*;

impl Corpus {
    /// Construct an N-provider Corpus against a PersistenceKit Storage.
    ///
    /// Builds one ordered provider slot per element of `models`, each keyed by
    /// its `model_id`. `models[0]` becomes the DEFAULT signal that the
    /// single-signal entry points delegate to. Every fan-out operation (ingest
    /// embed, reindex train, remove, destroy) runs across all slots, each under
    /// its own model_id — the VectorStore/BasisStore are already keyed by
    /// (model_id, model_version), so N providers' rows coexist with no schema
    /// change.
    ///
    /// - `storage`: A `Arc<dyn Storage>` instance.
    /// - `models`: One or more embedding model configurations, in priority
    ///   order. Must be non-empty, else `InvalidConfiguration`; `models[0]` is the
    ///   default signal. Distinct `model_id`s are expected — two slots with the
    ///   same model_id would key the same vector/basis rows and is a caller error.
    pub fn open_many(
        storage: Arc<dyn Storage>,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        if models.is_empty() {
            return Err(CorpusKitError::InvalidConfiguration(
                "Corpus requires at least one embedding model".into(),
            ));
        }

        open_current_schemas(
            storage.as_ref(),
            &corpus_declarations(),
            &former_ids(VectorStore::FORMER_KIT_IDS, VectorStore::KIT_ID),
        )?;

        let bundle_store = BundleStore::new(Arc::clone(&storage));
        // Synced chunks may arrive without a rollup. Recompute each root as a
        // read and write only a missing or changed root.
        bundle_store.recompute_all_corpus_merkle_roots()?;
        let erasure_store = CorpusErasureStore::new(Arc::clone(&storage));
        let estate_clocks = EstateClocks::shared(&storage)?;
        // The chunk clock seeds above every chunk and every held erasure stamp.
        estate_clocks.seed_chunks(&bundle_store, &erasure_store)?;
        // The binary resident array persists in the conventional `.vectors.vec`
        // sidecar beside the SQLite file (`default_sidecar_path`; None for
        // non-file backends, which then hold the array in memory only). The
        // SQLite table remains the durable source of truth: on open the sidecar
        // is loaded when its live_count matches the serving-generation binary
        // row count, otherwise rebuilt from the table on the first find_nearest.
        let vector_store = VectorStore::shared_for(
            Arc::clone(&storage),
            VectorStore::default_sidecar_path(&storage),
        )
        .map_err(crate::error::shared_store_open_error)?;
        let basis_store = BasisStore::new(Arc::clone(&storage));
        let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
        let removed_source_store = RemovedSourceStore::new(Arc::clone(&storage));

        let inverted_index = InvertedIndexStore::shared_for(&storage);

        // Warm-load chunk_source_map via bundle_store.chunk_source_pairs(), which
        // reads full chunk rows (text included) and keeps only id and source_id.
        let pairs = bundle_store.chunk_source_pairs()?;
        let mut initial_csm = std::collections::HashMap::with_capacity(pairs.len());
        for (uuid, source_id) in pairs {
            initial_csm.insert(uuid, source_id);
        }

        // Build one slot per model: handle, load-on-open, fresh blob and cached modelID.
        let mut slots: Vec<ProviderSlot> = Vec::with_capacity(models.len());
        for model in models {
            slots.push(Self::build_slot(model, &basis_store, &counts_store)?);
        }

        let corpus = Corpus {
            storage: Arc::clone(&storage),
            bundle_store,
            estate_clocks,
            inverted_index,
            rebuild_duty: Mutex::new(None),
            chunk_source_map: Mutex::new(initial_csm),
            vector_store,
            basis_store,
            counts_store,
            removed_source_store,
            slots,
            ingest_queue: Mutex::new(None),
            encode_speed: Mutex::new(EncodeSpeed::Foreground),
            on_encoded: Mutex::new(None),
            // Sanctioned outermost real-clock default; tests inject with `with_drain_clock`.
            claim_gate: None,
            drain_clock: Arc::new(std::time::SystemTime::now),
            refused_ingest: Mutex::new(BTreeMap::new()),
            #[cfg(any(test, feature = "test-seams"))]
            ingest_failure_hook: Mutex::new(None),
            #[cfg(any(test, feature = "test-seams"))]
            forced_float_error: Mutex::new(None),
            training_path_decisions: Mutex::new(BTreeMap::new()),
        };

        corpus.reconcile_erasure_derived_state()?;
        Ok(corpus)
    }
}
