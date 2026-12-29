// codechi:test rit
// Past 150 lines: every float-lane outcome (VocabMiss, ProviderOptOut, EmptyQuery, NoFloatRows, Hits, monitoring off and on), one test each, as one table of outcomes.
use super::*;

/// INTERFACE:3553-3554; Swift trainedRIWithOOVQueryYieldsVocabMiss.
#[test]
fn trained_ri_with_oov_query_yields_vocab_miss() {
    let _guard = shared_lock();
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    let corpus = Corpus::open(storage, EmbeddingModelConfig::RandomIndexing {
        provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
    }).unwrap();
    corpus.ingest_batch(&[
        ("car engine".into(), "vehicle-0".into(), NOW_MILLIS),
        ("vehicle fuel".into(), "vehicle-1".into(), NOW_MILLIS),
    ]).unwrap();
    corpus.reindex(NOW_MILLIS).unwrap();
    let outcome = corpus.float_nearest("zxqvmlkj99 wvbnrqxp88 qqzxcvbnm77", 5);
    assert!(matches!(outcome, FloatLaneOutcome::UnavailableNoVocabHit), "{outcome:?}");
}

/// INTERFACE:3553-3554; Swift neverTrainedRIProviderYieldsProviderOptOut.
#[test]
fn never_trained_ri_provider_yields_provider_opt_out() {
    let _guard = shared_lock();
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    let corpus = Corpus::open_with_provider(storage, Box::new(corpus_kit_providers::RandomIndexingProvider::new())).unwrap();
    let outcome = corpus.float_nearest("car engine", 5);
    assert!(matches!(outcome, FloatLaneOutcome::UnavailableProviderOptOut), "{outcome:?}");
}

/// §1-rust EmptyQuery: empty query string → EmptyQuery outcome, no telemetry.
#[test]
fn float_lane_outcome_empty_query_string() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let outcome = corpus.float_nearest("", 10);
    assert!(
        matches!(outcome, FloatLaneOutcome::EmptyQuery),
        "empty query must produce EmptyQuery outcome; got {:?}", outcome
    );
}

/// §1-rust EmptyQuery: limit 0 → EmptyQuery outcome.
#[test]
fn float_lane_outcome_zero_limit() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let outcome = corpus.float_nearest("something", 0);
    assert!(
        matches!(outcome, corpus_kit::FloatLaneOutcome::EmptyQuery),
        "limit=0 must produce EmptyQuery outcome; got {:?}", outcome
    );
}

/// §2-rust NoFloatRows: deterministic provider on an empty corpus has no float
/// rows stored → UnavailableNoFloatRows (not UnavailableProviderOptOut, because
/// the deterministic FloatSimHashEmbeddingProvider returns a valid probe).
#[test]
fn float_lane_outcome_no_float_rows_empty_corpus() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let outcome = corpus.float_nearest("dense float lane test", 10);
    assert!(
        matches!(outcome, FloatLaneOutcome::UnavailableNoFloatRows),
        "empty corpus must produce UnavailableNoFloatRows; got {:?}", outcome
    );
}

/// §3-rust Hits: after ingest, float_nearest must return Hits with ≥1 result.
/// The deterministic provider returns floats, so float rows ARE stored.
#[test]
fn float_lane_outcome_hits_after_ingest() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus
        .ingest(
            "The dense float lane produces cosine-ranked hits via pooled embeddings.",
            "doc-float-hits",
            NOW_MILLIS,
        )
        .expect("ingest must succeed");
    let outcome = corpus.float_nearest("float embeddings", 5);
    match outcome {
        FloatLaneOutcome::Hits(results) => {
            assert!(!results.is_empty(), ".Hits must contain at least one result");
            // Every similarity must be in the cosine range [-1, 1].
            for (id, sim) in &results {
                assert!(
                    *sim >= -1.0 && *sim <= 1.0,
                    "similarity must be in [-1, 1]; id={} sim={}", id, sim
                );
                assert!(!id.is_empty(), "item_id must be non-empty");
            }
        }
        _ => panic!("expected Hits after ingest"),
    }
}

/// §4-rust Conformance: telemetry must not alter result content or order.
/// Run float_nearest with monitoring off, then on; compares outcome variant,
/// hit count, and item IDs — similarity values are not compared.
#[test]
fn float_lane_outcome_identical_with_monitoring_off_and_on() {
    use intellectus_lib::{StatSample, StatsSink};
    use std::sync::{Arc, Mutex as StdMutex};

    // Shared capturing sink.
    #[derive(Default)]
    struct VecSink(StdMutex<Vec<StatSample>>);
    impl StatsSink for VecSink {
        fn receive(&self, s: StatSample) {
            self.0.lock().unwrap().push(s);
        }
    }

    let _telemetry = telemetry_lock();
    Intellectus::set_enabled(false);
    let corpus = make_corpus();
    corpus
        .ingest(
            "Conformance: telemetry must not alter floatNearest results.",
            "doc-conformance-rust",
            NOW_MILLIS,
        )
        .expect("ingest must succeed");

    // Run with monitoring OFF.
    let outcome_off = corpus.float_nearest("telemetry results", 5);

    // Run with monitoring ON. The guard restores the defaults when it drops.
    let sink = Arc::new(VecSink::default());
    Intellectus::install(sink.clone() as Arc<dyn intellectus_lib::StatsSink>);
    Intellectus::set_enabled(true);
    let outcome_on = corpus.float_nearest("telemetry results", 5);

    // Both outcomes must have the same variant and same hit count.
    match (outcome_off, outcome_on) {
        (FloatLaneOutcome::Hits(off), FloatLaneOutcome::Hits(on)) => {
            assert_eq!(off.len(), on.len(),
                "hit count must be identical on/off; off={} on={}", off.len(), on.len());
            for (i, ((off_id, _), (on_id, _))) in off.iter().zip(on.iter()).enumerate() {
                assert_eq!(off_id, on_id,
                    "hit[{}].item_id must match; off={} on={}", i, off_id, on_id);
            }
        }
        (FloatLaneOutcome::UnavailableNoFloatRows,
         FloatLaneOutcome::UnavailableNoFloatRows) => {}
        (FloatLaneOutcome::UnavailableProviderOptOut,
         FloatLaneOutcome::UnavailableProviderOptOut) => {}
        (FloatLaneOutcome::EmptyQuery,
         FloatLaneOutcome::EmptyQuery) => {}
        (off, on) => panic!("outcome variant mismatch: off={:?} on={:?}", off, on),
    }

    // When monitoring was on, at least one metric must have been emitted.
    let count = sink.0.lock().unwrap().len();
    assert!(count > 0,
        "at least one metric must be emitted when monitoring is enabled; got 0");
}
