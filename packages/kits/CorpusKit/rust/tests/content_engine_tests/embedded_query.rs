// codechi:test rit
use super::*;

/// The embedded form returns, signal for signal and id for id, what the
/// string form returns; an id with no stored row is absent from both.
#[test]
fn embedded_similarity_equals_the_string_form() {
    use synapsekit::engine::metric::FloatMetric;
    let engine = two_signal_engine();
    let ids: Vec<String> = ["doc0", "doc1", "doc2", "doc3", "doc4", "never-indexed"].iter().map(|s| s.to_string()).collect();
    let via_text = engine.float_similarity_per_signal("alpha", &ids, FloatMetric::Cosine);
    let vectors = engine.embed_query_per_signal("alpha");
    let via_vectors = engine.float_similarity_per_signal_embedded(&vectors, &ids, FloatMetric::Cosine);
    let models: Vec<&str> = via_text.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(models, vec!["test-spread-a", "test-spread-b"]);
    assert_eq!(via_text, via_vectors, "the two forms agree signal for signal");
    for (model, similarities) in &via_text {
        assert_eq!(similarities.len(), 5, "{model}: every indexed id is scored");
        assert!(!similarities.contains_key("never-indexed"), "an id with no row is absent");
    }
}

/// `embed_query_per_signal` holds one vector per held signal, the provider's
/// own embedding; an empty query embeds nothing.
#[test]
fn embedded_query_per_signal_holds_each_signals_vector() {
    use synapsekit::EmbeddingProvider;
    let engine = two_signal_engine();
    let vectors = engine.embed_query_per_signal("alpha");
    let mut keys: Vec<&String> = vectors.keys().collect();
    keys.sort();
    assert_eq!(keys, vec!["test-spread-a", "test-spread-b"]);
    let direct = SpreadProvider { model: "test-spread-a".into() }.embed_float("alpha").unwrap();
    assert_eq!(vectors["test-spread-a"], direct);
    assert!(engine.embed_query_per_signal("").is_empty());
}

/// A signal the embedding map does not name scores nothing.
#[test]
fn embedded_signal_without_an_embedding_scores_nothing() {
    use synapsekit::engine::metric::FloatMetric;
    let engine = two_signal_engine();
    let mut vectors = engine.embed_query_per_signal("alpha");
    vectors.remove("test-spread-b");
    let ids: Vec<String> = vec!["doc0".into(), "doc1".into()];
    let result = engine.float_similarity_per_signal_embedded(&vectors, &ids, FloatMetric::Cosine);
    let by_model: std::collections::HashMap<&str, usize> =
        result.iter().map(|(m, s)| (m.as_str(), s.len())).collect();
    assert_eq!(by_model["test-spread-a"], 2);
    assert_eq!(by_model["test-spread-b"], 0);
}

/// The nearest lane with the embeddings handed in returns the outcomes and
/// discrimination signals of the lane that embeds the query itself.
#[test]
fn embedded_nearest_equals_the_text_nearest() {
    let _guard = shared_lock();
    use synapsekit::engine::metric::FloatMetric;
    let engine = two_signal_engine();
    let vectors = engine.embed_query_per_signal("alpha beta");
    let via_text = engine.float_nearest_per_signal_with_discrimination("alpha beta", 3, FloatMetric::Cosine);
    let via_vectors = engine.float_nearest_per_signal_with_discrimination_embedded(
        "alpha beta", &vectors, 3, FloatMetric::Cosine);
    assert_eq!(via_text.len(), 2);
    assert_eq!(via_vectors.len(), 2);
    for (a, b) in via_text.iter().zip(via_vectors.iter()) {
        assert_eq!(a.0, b.0);
        assert_eq!(format!("{:?}", a.1), format!("{:?}", b.1), "{}: same outcome", a.0);
        assert_eq!(a.2.as_ref().map(|d| d.relative_spread), b.2.as_ref().map(|d| d.relative_spread));
    }
}

/// SPEC 3422, INTERFACE 3602-3609, 3614-3618; twin FloatSimilarityEmbeddedTests.aDarkSlotStaysDarkUnderTheEmbeddedForm.
#[test]
fn a_dark_slot_stays_dark_under_the_embedded_form() {
    struct EmptyProvider;
    impl synapsekit::EmbeddingProvider for EmptyProvider {
        fn model_id(&self) -> &str { "test-empty-v1" }
        fn model_version(&self) -> &str { "1.0.0" }
        fn embed(&self, _: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
            Ok(engram_lib::Engram::ZERO)
        }
        fn embed_float(&self, _: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
            Ok(Vec::new())
        }
    }
    let _guard = shared_lock();
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
    let engine = CorpusContentEngine::open(Arc::clone(&storage), config,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Pretrained { provider: Box::new(EmptyProvider) }]).expect("engine");
    source.put("alpha", "doc0", NOW).expect("put");
    engine.index_content("doc0", NOW).expect("index");
    let vectors = engine.embed_query_per_signal("alpha");
    assert!(vectors.is_empty());
    let outcomes = engine.float_nearest_per_signal_with_discrimination_embedded(
        "alpha", &vectors, 3, synapsekit::engine::metric::FloatMetric::Cosine);
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].0, "test-empty-v1");
    assert!(matches!(outcomes[0].1, corpus_kit::FloatLaneOutcome::UnavailableProviderOptOut));
}
