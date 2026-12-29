// codechi:test rit
// Past 150 lines: the §3 metric-shape cases for insert and recall, each checking every metric's name, value and tags.
use super::*;

// ---- §3 Metric shapes ----

/// BundleStore::insert emits corpuskit.ingest.latency_ms (>= 0) and
/// corpuskit.ingest.chunk_count (== len of batch) with correct tags.
#[test]
fn insert_metric_shapes() {
    let _telemetry = telemetry_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_bundle_store();
    let chunks = make_three_chunks();
    let expected_count = chunks.len() as f64;
    store.insert(&chunks, 1_000_000).expect("insert must succeed");

    let samples = sink.all_samples();
    let ck_samples: Vec<&StatSample> = samples
        .iter()
        .filter(|s| {
            if let StatSample::Metric { name, .. } = s {
                name.starts_with("corpuskit.")
            } else {
                false
            }
        })
        .collect();

    assert_eq!(
        ck_samples.len(),
        2,
        "insert must emit 2 corpuskit.* metrics; got {}",
        ck_samples.len()
    );

    // First metric: latency_ms.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.first().copied() {
        assert_eq!(name, "corpuskit.ingest.latency_ms");
        assert!(*value >= 0.0, "latency_ms must be >= 0; got {}", value);
        assert_eq!(
            tags.get("kit").map(|s| s.as_str()),
            Some("CorpusKit"),
            "latency_ms must carry kit=CorpusKit tag"
        );
    } else {
        panic!("expected Metric at index 0; got {:?}", ck_samples.first());
    }

    // Second metric: chunk_count.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.get(1).copied() {
        assert_eq!(name, "corpuskit.ingest.chunk_count");
        assert_eq!(
            *value, expected_count,
            "chunk_count must equal batch size ({}); got {}",
            expected_count, value
        );
        assert_eq!(
            tags.get("kit").map(|s| s.as_str()),
            Some("CorpusKit"),
            "chunk_count must carry kit=CorpusKit tag"
        );
    } else {
        panic!("expected Metric at index 1; got {:?}", ck_samples.get(1));
    }
}

/// recall emits four corpuskit.* metrics in order with correct names,
/// values, and tags.
#[test]
fn recall_metric_shapes() {
    let _telemetry = telemetry_lock();

    // Build stores with monitoring OFF.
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

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let results = recall(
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

    let expected_result_count = results.len() as f64;

    let ck_samples: Vec<StatSample> = sink
        .all_samples()
        .into_iter()
        .filter(|s| {
            if let StatSample::Metric { name, .. } = s {
                name.starts_with("corpuskit.")
            } else {
                false
            }
        })
        .collect();

    assert_eq!(
        ck_samples.len(),
        4,
        "recall must emit 4 corpuskit.* metrics; got {}",
        ck_samples.len()
    );

    // Metric 0: latency_ms.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.get(0) {
        assert_eq!(name, "corpuskit.recall.latency_ms");
        assert!(*value >= 0.0, "latency_ms must be >= 0; got {}", value);
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("CorpusKit"));
        assert_eq!(
            tags.get("model_id").map(|s| s.as_str()),
            Some("test-model")
        );
    } else {
        panic!("expected Metric at index 0");
    }

    // Metric 1: vector_result_count.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.get(1) {
        assert_eq!(name, "corpuskit.recall.vector_result_count");
        assert!(
            *value >= 0.0,
            "vector_result_count must be >= 0; got {}",
            value
        );
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("CorpusKit"));
        assert_eq!(
            tags.get("model_id").map(|s| s.as_str()),
            Some("test-model")
        );
    } else {
        panic!("expected Metric at index 1");
    }

    // Metric 2: keyword_result_count.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.get(2) {
        assert_eq!(name, "corpuskit.recall.keyword_result_count");
        assert!(
            *value >= 0.0,
            "keyword_result_count must be >= 0; got {}",
            value
        );
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("CorpusKit"));
    } else {
        panic!("expected Metric at index 2");
    }

    // Metric 3: result_count.
    if let Some(StatSample::Metric { name, value, tags, .. }) = ck_samples.get(3) {
        assert_eq!(name, "corpuskit.recall.result_count");
        assert_eq!(
            *value, expected_result_count,
            "result_count must equal results.len(); got {}",
            value
        );
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("CorpusKit"));
        assert_eq!(
            tags.get("model_id").map(|s| s.as_str()),
            Some("test-model")
        );
    } else {
        panic!("expected Metric at index 3");
    }
}
