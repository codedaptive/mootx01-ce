// open_with_provider.rs: `Corpus::open_with_provider`, the test-only constructor (test-seams).

use super::*;

impl Corpus {
    /// Test-only constructor that accepts an `EmbeddingProvider` directly.
    ///
    /// Allows test suites
    /// to inject a custom provider (e.g. one whose `embed_float` always errors) so
    /// the `UnavailableProviderOptOut` path can be force-tested without modifying
    /// production code. Available only when the `test-seams` feature is enabled.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn open_with_provider(
        storage: Arc<dyn Storage>,
        provider: Box<dyn EmbeddingProvider>,
    ) -> CorpusKitResult<Self> {
        open_current_schemas(
            storage.as_ref(),
            &corpus_declarations(),
            &former_ids(VectorStore::FORMER_KIT_IDS, VectorStore::KIT_ID),
        )?;

        let bundle_store = BundleStore::new(Arc::clone(&storage));
        bundle_store.recompute_all_corpus_merkle_roots()?;
        let erasure_store = CorpusErasureStore::new(Arc::clone(&storage));
        let estate_clocks = EstateClocks::shared(&storage)?;
        // The chunk clock seeds above every chunk and every held erasure stamp.
        estate_clocks.seed_chunks(&bundle_store, &erasure_store)?;
        let vector_store = VectorStore::shared_for(
            Arc::clone(&storage),
            VectorStore::default_sidecar_path(&storage),
        )
        .map_err(crate::error::shared_store_open_error)?;
        let basis_store = BasisStore::new(Arc::clone(&storage));
        let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
        let removed_source_store = RemovedSourceStore::new(Arc::clone(&storage));

        let inverted_index = InvertedIndexStore::shared_for(&storage);

        // Warm-load chunk_source_map via bundle_store.chunk_source_pairs(), which reads full chunk rows.
        let pairs = bundle_store.chunk_source_pairs()?;
        let mut initial_csm = std::collections::HashMap::with_capacity(pairs.len());
        for (uuid, source_id) in pairs {
            initial_csm.insert(uuid, source_id);
        }

        // The test seam receives a plain Box<dyn EmbeddingProvider>; Rust has no
        // runtime downcast to a trait object, so an injected provider is always
        // held as Plain (non-trainable). Load-on-open does not apply here. Cache
        // the provider modelID for `model_id()`. The injected provider becomes
        // the corpus's single (default) slot — N=1.
        let model_id = provider.model_id().to_string();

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
            slots: vec![ProviderSlot {
                handle: Mutex::new(ProviderHandle::Plain(provider)),
                // The injected test provider is Plain (non-trainable) — no fresh
                // blob, no maintained-counts accumulator.
                fresh_basis_blob: None,
                counts: Mutex::new(None),
                model_id,
                basis_digest: Mutex::new("stateless@test".to_string()),
            }],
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
