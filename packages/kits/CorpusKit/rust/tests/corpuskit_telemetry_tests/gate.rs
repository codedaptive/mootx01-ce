// codechi:test rit
// Past 150 lines: the §1 and §2 monitoring-gate cases: insert and recall emit no corpuskit.* metric with monitoring off and exactly their set with it on.
use super::*;

// ---- §1 Disabled gate ----

/// BundleStore::insert must not emit any corpuskit.* metrics when monitoring
/// is disabled.
#[test]
fn insert_no_metric_when_disabled() {
    let _telemetry = telemetry_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let store = make_fresh_bundle_store();
    let chunks = make_three_chunks();
    store.insert(&chunks, 1_000_000).expect("insert must succeed");

    assert_eq!(
        sink.count_prefix("corpuskit."),
        0,
        "insert must not emit corpuskit.* when monitoring is disabled"
    );
}

/// recall must not emit any corpuskit.* metrics when monitoring is disabled.
#[test]
fn recall_no_metric_when_disabled() {
    let _telemetry = telemetry_lock();

    // Build the stores and populate them with monitoring OFF.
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
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    for chunk in &chunks {
        let tokens = default_keyword_tokens(chunk.text.as_str());
        inverted_index.index(&chunk.id.to_string(), &tokens).expect("index chunk");
    }

    // Now install the sink and keep monitoring disabled.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let _ = recall(
        &test_probe(),
        "alpha",
        "test-model",
        3,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall must succeed");

    assert_eq!(
        sink.count_prefix("corpuskit."),
        0,
        "recall must not emit corpuskit.* when monitoring is disabled"
    );
}

// ---- §2 Enabled gate ----

/// BundleStore::insert must emit exactly two corpuskit.* metrics when
/// monitoring is enabled: corpuskit.ingest.latency_ms and
/// corpuskit.ingest.chunk_count.
#[test]
fn insert_emits_two_metrics_when_enabled() {
    let _telemetry = telemetry_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_bundle_store();
    let chunks = make_three_chunks();
    store.insert(&chunks, 1_000_000).expect("insert must succeed");

    let ck_count = sink.count_prefix("corpuskit.");
    assert_eq!(
        ck_count,
        2,
        "insert must emit exactly 2 corpuskit.* metrics (latency_ms + chunk_count); got {}",
        ck_count
    );
}

/// recall must emit exactly four corpuskit.* metrics when monitoring is
/// enabled: latency_ms, vector_result_count, keyword_result_count, result_count.
#[test]
fn recall_emits_four_metrics_when_enabled() {
    let _telemetry = telemetry_lock();

    // Build stores with monitoring OFF so the insert emissions don't
    // contaminate the recall count.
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
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    for chunk in &chunks {
        let tokens = default_keyword_tokens(chunk.text.as_str());
        inverted_index.index(&chunk.id.to_string(), &tokens).expect("index chunk");
    }

    // Enable monitoring + capturing sink for the recall call.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = recall(
        &test_probe(),
        "alpha",
        "test-model",
        3,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall must succeed");

    let ck_count = sink.count_prefix("corpuskit.");
    assert_eq!(
        ck_count,
        4,
        "recall must emit exactly 4 corpuskit.* metrics; got {}",
        ck_count
    );
}
