// Engine fixtures: the engines, test providers and content sources the content-engine test files use.
// Past 150 lines: the fixtures the content-engine test files share; one setup file keeps them in one place.
use super::*;

/// Two held signals over five indexed documents.
pub(crate) fn two_signal_engine() -> CorpusContentEngine {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![
            EmbeddingModelConfig::Pretrained { provider: Box::new(SpreadProvider { model: "test-spread-a".into() }) },
            EmbeddingModelConfig::Pretrained { provider: Box::new(SpreadProvider { model: "test-spread-b".into() }) },
        ],
    )
    .expect("open engine");
    for (i, text) in ["alpha beta", "gamma delta", "epsilon", "zeta eta theta", "iota"].iter().enumerate() {
        store.put(text, &format!("doc{i}"), NOW).unwrap();
        engine.index_content(&format!("doc{i}"), NOW).unwrap();
    }
    engine
}

#[derive(Default)]
pub(crate) struct ReindexConcurrencyProbe {
    active: AtomicUsize,
    pub(crate) peak: AtomicUsize,
}

impl ReindexConcurrencyProbe {
    fn enter(&self) {
        let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(active, Ordering::SeqCst);
    }

    fn leave(&self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(crate) struct ReindexConcurrencyProvider {
    pub(crate) probe: Arc<ReindexConcurrencyProbe>,
}

impl synapsekit::EmbeddingProvider for ReindexConcurrencyProvider {
    fn model_id(&self) -> &str {
        "reindex-concurrency-probe"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }

    fn embed_pair(
        &self,
        _text: &str,
    ) -> Result<(engram_lib::Engram, Vec<f32>), synapsekit::SynapseKitError> {
        self.probe.enter();
        std::thread::sleep(Duration::from_millis(20));
        self.probe.leave();
        Ok((engram_lib::Engram::ZERO, vec![1.0]))
    }
}

pub(crate) fn released_float_estate() -> (CorpusContentEngine, Arc<CorpusDocumentStore>, Arc<dyn Storage>) {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    store.put("harbour ferry and tide", "seed-a", NOW).unwrap();
    store.put("copper lantern and harbour", "seed-b", NOW).unwrap();
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        ).unwrap(),
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
        }],
    ).unwrap();
    engine.train_trainable_slots(NOW, false).unwrap();
    engine.index_content("seed-a", NOW).unwrap();
    engine.index_content("seed-b", NOW).unwrap();

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    let key = VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1);
    assert!(claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(&key));
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert!(storage.row_store().count("vectors", Some(&predicate)).unwrap() > 0);
    claims.release_claim(corpus_kit::CLAIMS_CONSUMER, &key).unwrap();
    storage.row_store().delete("vectors", &predicate).unwrap();
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(&key));
    assert_eq!(storage.row_store().count("vectors", Some(&predicate)).unwrap(), 0);
    (engine, store, storage)
}

/// Thirty indexed documents `doc00` … `doc29` under the two spread signals:
/// enough rows that a scope of ten ranks below the estate-wide head.
pub(crate) fn thirty_doc_engine() -> CorpusContentEngine {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![
            EmbeddingModelConfig::Pretrained { provider: Box::new(SpreadProvider { model: "test-spread-a".into() }) },
            EmbeddingModelConfig::Pretrained { provider: Box::new(SpreadProvider { model: "test-spread-b".into() }) },
        ],
    )
    .expect("open engine");
    for i in 0..30 {
        let id = format!("doc{i:02}");
        store.put(&format!("text {i} of thirty"), &id, NOW).unwrap();
        engine.index_content(&id, NOW).unwrap();
    }
    engine
}

/// The scope the scoped tests read: every third document.
pub(crate) fn scoped_test_scope() -> std::collections::HashSet<String> {
    (0..30).step_by(3).map(|i| format!("doc{i:02}")).collect()
}

/// Brute force over `scope`: every scoped id's back-fill similarity per
/// signal, ranked nearest (or farthest) first with ties by id, cut at `limit`.
pub(crate) fn brute_force_scoped(
    engine: &CorpusContentEngine, query: &str, scope: &std::collections::HashSet<String>, limit: usize, nearest: bool,
) -> std::collections::HashMap<String, Vec<(String, f32)>> {
    use synapsekit::engine::metric::FloatMetric;
    let vectors = engine.embed_query_per_signal(query);
    let mut ids: Vec<String> = scope.iter().cloned().collect();
    ids.sort();
    engine.float_similarity_per_signal_embedded(&vectors, &ids, FloatMetric::Cosine).into_iter().map(|(model, sims)| {
        let mut ranked: Vec<(String, f32)> = sims.into_iter().collect();
        ranked.sort_by(|a, b| {
            let ord = if nearest { b.1.partial_cmp(&a.1) } else { a.1.partial_cmp(&b.1) };
            ord.unwrap().then_with(|| a.0.cmp(&b.0))
        });
        ranked.truncate(limit);
        (model, ranked)
    }).collect()
}

/// The scoped nearest ids of "text 7 of thirty" over every third document,
/// limit 4, under the spread provider: recorded from the Swift port and
/// asserted verbatim by both ports.
pub(crate) const SCOPED_CONFORMANCE_VECTOR: [&str; 4] = ["doc09", "doc15", "doc00", "doc06"];

pub(crate) fn ri_config() -> EmbeddingModelConfig {
    use corpus_kit_providers::RandomIndexingProvider;
    EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }
}

// Lists IDs that cannot be resolved alongside the mutable source's records.
pub(crate) struct MissingPendingSource {
    pub(crate) source: Arc<MutableSource>,
    pub(crate) missing_ids: Vec<CorpusContentId>,
}

impl CorpusContentSource for MissingPendingSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        self.source.record(id)
    }

    fn changes(
        &self,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        self.source.changes(cursor, limit)
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids = self.source.active_content_ids()?;
        ids.extend(self.missing_ids.iter().cloned());
        ids.sort();
        Ok(ids)
    }
}

// This test double only reaches the unresolved-reference guard; no delta is folded.
pub(crate) struct FoldSafeGuardProvider(pub(crate) corpus_kit_providers::RandomIndexingProvider);

impl synapsekit::EmbeddingProvider for FoldSafeGuardProvider {
    fn model_id(&self) -> &str { self.0.model_id() }
    fn model_version(&self) -> &str { self.0.model_version() }
    fn embed(&self, text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> { self.0.embed(text) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> { self.0.embed_float(text) }
}

impl corpus_kit::TrainableEmbeddingBasis for FoldSafeGuardProvider {
    fn train_on_corpus(&mut self, texts: &[&str]) { self.0.train_on_corpus(texts); }
    fn accumulate_training(&mut self, texts: &[&str]) { self.0.accumulate_training(texts); }
    fn finalize_training(&mut self) { self.0.finalize_training(); }
    fn serialize_basis(&self) -> Vec<u8> { self.0.serialize_basis() }
    fn reconstruct_basis(&self, bytes: &[u8]) -> Result<Box<dyn synapsekit::EmbeddingProvider>, CorpusKitError> {
        Ok(Box::new(Self(corpus_kit_providers::RandomIndexingProvider::from_serialized_basis(bytes)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?)))
    }
    fn release_basis(&mut self) { self.0.release_basis(); }
    fn reconstruct_trainable_basis(&self, bytes: &[u8]) -> Result<Box<dyn corpus_kit::TrainableEmbeddingBasis>, CorpusKitError> {
        Ok(Box::new(Self(corpus_kit_providers::RandomIndexingProvider::from_serialized_basis(bytes)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?)))
    }
    fn add_to_counts(&mut self, text: &str) { self.0.add_to_counts(text); }
    fn serialize_counts(&self) -> Vec<u8> { self.0.serialize_counts() }
    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        corpus_kit::TrainableEmbeddingBasis::restore_counts(&mut self.0, bytes)
    }
    fn finalize_from_counts(&mut self) -> bool { self.0.finalize_from_counts() }
    fn counts_delta_fold_safe(&self) -> bool { true }
    fn counts_vocabulary_size(&self) -> usize { self.0.counts_vocabulary_size() }
}

pub(crate) struct TemporarilyUnresolvedSource {
    pub(crate) source: Arc<MutableSource>,
    pub(crate) unresolved: std::sync::atomic::AtomicBool,
}

impl CorpusContentSource for TemporarilyUnresolvedSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        if id == "flaky" && self.unresolved.load(Ordering::SeqCst) {
            return Ok(None);
        }
        self.source.record(id)
    }

    fn changes(
        &self,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        self.source.changes(cursor, limit)
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        self.source.active_content_ids()
    }
}
