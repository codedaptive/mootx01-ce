// codechi:test rit
// recall with a distance-0 probe: the vector lane's score is Some(0.0), never None.
use super::*;

// ─── Distance-0 recall produces non-None vector_score ─────────────────────

/// When the probe Engram is identical to a stored engram (Hamming distance 0),
/// vector_score in ScoredChunk must be Some(0.0), not None.
/// The nil-for-zero convention must not map distance-0 to None.
#[test]
fn distance_zero_probe_produces_non_none_vector_score() {
    let _guard = shared_lock();

    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = VectorStore::open_shared(vector_storage).expect("vector store");
    let bundle_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let bundle_store = BundleStore::open(bundle_storage).expect("bundle store");

    let now_hlc = HLC { physical_time: 0, logical_count: 0, node_id: 1 };
    let chunk = Chunk::new(
        Uuid::new_v4(),
        "src-d0",
        0,
        14,
        "distance zero",
        now_hlc,
        BTreeMap::new(),
    );
    bundle_store.insert(&[chunk.clone()], 1_000_000).expect("insert chunk");

    // Index keyword lane via InvertedIndexStore (SQLite-backed, in-memory for tests).
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    let tokens = default_keyword_tokens(chunk.text.as_str());
    inverted_index.index(&chunk.id.to_string(), &tokens).expect("index chunk");

    // Store the engram and use the IDENTICAL engram as the probe → distance 0.
    let stored_engram = Engram::new(0xCAFE_BABE, 0, 0, 0);
    vector_store
        .add_vector(&chunk.id.to_string(), &stored_engram, "test-model", "1.0", 0)
        .expect("add_vector");

    let probe = stored_engram; // identical → distance 0
    let results = recall(
        &probe,
        "distance zero",
        "test-model",
        5,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall");

    assert_eq!(results.len(), 1, "one chunk in corpus, one result expected");
    // vector_score must be Some: distance-0 is the best possible match, not a miss.
    assert!(
        results[0].vector_score.is_some(),
        "distance-0 match must produce Some(vector_score), got None"
    );
    // The raw Hamming distance is 0 → raw score is 0.0.
    if let Some(vs) = results[0].vector_score {
        assert!(
            vs.abs() < 1e-6,
            "distance-0 raw vector_score must be 0.0, got {}",
            vs
        );
    }
}
