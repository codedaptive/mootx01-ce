// codechi:test rit
use genius_locus_kit::{ExternalCorpus, ExternalEntry};

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};

use super::support::{make_storage, T0_MILLIS};

// MARK: - ExternalCorpus parity tests

#[test]
fn hybrid_recall_returns_results_for_ingested_content() {
    let corpus = CorpusContentEngine::standalone_on(make_storage(), vec![EmbeddingModelConfig::Deterministic])
        .expect("Corpus::open");

    // Ingest documents matching the corpus entries.
    corpus
        .ingest("the quick brown fox jumps", "entry-0", T0_MILLIS)
        .expect("ingest entry-0");
    corpus
        .ingest("pack my box with liquor jugs", "entry-1", T0_MILLIS)
        .expect("ingest entry-1");

    let external = ExternalCorpus::new(
        "test",
        vec![
            ExternalEntry::new("e0", "quick brown fox", vec![]),
            ExternalEntry::new("e1", "liquor jugs", vec![]),
        ],
    );

    let results = external
        .hybrid_recall(&corpus, 5, T0_MILLIS)
        .expect("hybrid_recall");

    assert_eq!(results.len(), 2, "one result list per entry");
    assert!(!results[0].is_empty(), "entry-0 should match ingested content");
    assert!(!results[1].is_empty(), "entry-1 should match ingested content");

    for hit in &results[0] {
        assert!(hit.score > 0.0, "fused score must be positive");
    }
}

#[test]
fn hybrid_recall_skips_empty_content_entries() {
    let corpus = CorpusContentEngine::standalone_on(make_storage(), vec![EmbeddingModelConfig::Deterministic])
        .expect("Corpus::open");

    let external = ExternalCorpus::new(
        "partial",
        vec![
            ExternalEntry::new("e1", "non-empty", vec![]),
            ExternalEntry::new("e2", "", vec![]),
            ExternalEntry::new("e3", "   ", vec![]),
        ],
    );

    let results = external
        .hybrid_recall(&corpus, 5, T0_MILLIS)
        .expect("hybrid_recall");

    assert_eq!(results.len(), 3, "results are index-aligned with entries");
    assert!(results[1].is_empty(), "empty content → empty result");
    assert!(results[2].is_empty(), "whitespace-only → empty result");
}

#[test]
fn hybrid_recall_on_empty_corpus_returns_empty_results() {
    let corpus = CorpusContentEngine::standalone_on(make_storage(), vec![EmbeddingModelConfig::Deterministic])
        .expect("Corpus::open");
    // No documents ingested.

    let external = ExternalCorpus::new(
        "no-match",
        vec![ExternalEntry::new("x1", "content with no match", vec![])],
    );

    let results = external
        .hybrid_recall(&corpus, 5, T0_MILLIS)
        .expect("hybrid_recall");

    assert_eq!(results.len(), 1);
    assert!(results[0].is_empty(), "empty corpus → no matching content");
}
