// codechi:test rit
use super::*;

// ---- §4 Conformance gate ----

/// recall results are byte-identical with monitoring disabled and enabled.
/// Uses a single shared store populated once so chunk IDs are identical
/// across both recall calls.
#[test]
fn recall_results_unchanged_by_telemetry() {
    let _telemetry = telemetry_lock();

    // Build a single shared store with monitoring OFF.
    Intellectus::set_enabled(false);
    let bundle_store = make_fresh_bundle_store();
    let vector_store = make_fresh_vector_store();
    let chunks = make_three_chunks();
    bundle_store.insert(&chunks, 1_000_000).expect("insert");
    let engrams = [
        Engram::new(0x1, 0, 0, 0),
        Engram::new(0x3, 0, 0, 0),
        Engram::new(0x7, 0, 0, 0),
    ];
    for (chunk, eng) in chunks.iter().zip(engrams.iter()) {
        vector_store
            .add_vector(&chunk.id.to_string(), eng, "test-model", "1.0", 0)
            .expect("add_vector");
    }
    // Build keyword index once; used for both recall calls (off + on).
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    for chunk in &chunks {
        let tokens = default_keyword_tokens(chunk.text.as_str());
        inverted_index.index(&chunk.id.to_string(), &tokens).expect("index chunk");
    }

    // Recall 1: monitoring OFF.
    let results_off = recall(
        &test_probe(),
        "alpha",
        "test-model",
        3,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall off");

    // Recall 2: monitoring ON. Same store, same query.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let results_on = recall(
        &test_probe(),
        "alpha",
        "test-model",
        3,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall on");

    // Results must be identical.
    assert_eq!(
        results_off.len(),
        results_on.len(),
        "recall must return same count with monitoring off and on"
    );
    for i in 0..results_off.len() {
        assert_eq!(
            results_off[i].chunk.id, results_on[i].chunk.id,
            "result[{}].chunk.id must match",
            i
        );
        assert_eq!(
            results_off[i].chunk.text, results_on[i].chunk.text,
            "result[{}].chunk.text must match",
            i
        );
        assert_eq!(
            results_off[i].score, results_on[i].score,
            "result[{}].score must match",
            i
        );
    }

    // Monitoring was on: at least four corpuskit.* metrics must have been emitted.
    assert!(
        sink.count_prefix("corpuskit.") >= 4,
        "at least 4 corpuskit.* metrics must be emitted when monitoring is enabled"
    );
}

/// insert + get round-trip returns the same chunk count and content regardless of monitoring state.
#[test]
fn insert_get_round_trip_unchanged_by_telemetry() {
    let _telemetry = telemetry_lock();

    let chunks = make_three_chunks();
    let target_id = chunks[0].id;

    // With monitoring OFF.
    Intellectus::set_enabled(false);
    let store_off = make_fresh_bundle_store();
    store_off.insert(&chunks, 1_000_000).expect("insert off");
    let fetched_off = store_off
        .get(target_id, None)
        .expect("get off")
        .expect("must exist");

    // With monitoring ON.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let store_on = make_fresh_bundle_store();
    store_on.insert(&chunks, 1_000_000).expect("insert on");
    let fetched_on = store_on
        .get(target_id, None)
        .expect("get on")
        .expect("must exist");

    // Chunk content must match.
    assert_eq!(fetched_off.id, fetched_on.id);
    assert_eq!(fetched_off.text, fetched_on.text);
    assert_eq!(fetched_off.source_id, fetched_on.source_id);
    assert_eq!(fetched_off.start_offset, fetched_on.start_offset);

    // Some corpuskit.* metrics must have been emitted (monitoring was on).
    assert!(
        sink.count_prefix("corpuskit.") > 0,
        "at least one corpuskit.* metric must be emitted when monitoring is enabled"
    );
}
