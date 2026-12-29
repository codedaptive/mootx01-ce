// codechi:test zit
use super::*;

// ── §6a: CorpusContentEngine::score_sub_spans delegation ─────────────────────

/// Verifies that `CorpusContentEngine::score_sub_spans` delegates correctly:
/// wires `self.source` (CorpusDocumentStore) and `slots[0]` provider (the
/// directional inference model) to `sub_span_scoring::score`. Uses
/// `DirectionalProvider`, which maps token-sum to one-hot 384-d, so
/// "alpha alpha alpha" (query ≡ doc1) scores higher than "omega omega omega"
/// (doc2, orthogonal direction).
#[test]
fn engine_score_sub_spans_returns_scored_results() {
    let (engine, store) = make_engine(Box::new(DirectionalProvider));
    store.put("alpha alpha alpha", "doc1", NOW_MS).unwrap();
    store.put("omega omega omega", "doc2", NOW_MS).unwrap();

    // score_sub_spans does NOT require index_content — it resolves records
    // directly via the source.
    let results = engine.score_sub_spans("alpha alpha alpha", &["doc1", "doc2"], SubSpanBudget::DEFAULT);

    assert!(!results.scores.is_empty(), "score_sub_spans must return scored results for content in source");

    let score1 = *results.scores.get("doc1").unwrap_or(&0.0);
    let score2 = *results.scores.get("doc2").unwrap_or(&0.0);
    assert!(
        score1 > score2,
        "doc1 (matching direction) must outscore doc2; doc1={score1}, doc2={score2}"
    );
}

#[test]
fn engine_score_sub_spans_absent_candidate_omitted() {
    let (engine, store) = make_engine(Box::new(DirectionalProvider));
    store.put("alpha alpha alpha", "present", NOW_MS).unwrap();

    let results = engine.score_sub_spans("alpha alpha alpha", &["present", "nonexistent"], SubSpanBudget::DEFAULT);

    assert!(results.scores.contains_key("present"), "present candidate must be scored");
    assert!(
        !results.scores.contains_key("nonexistent"),
        "absent candidate must be omitted"
    );
}

// ── §6b: Corpus::score_sub_spans — chunk-based path ─────────────────────────

/// Verifies that `Corpus::score_sub_spans` uses the BundleStore chunk path
/// and returns non-empty results for ingested content. Uses `DirectionalProvider`.
#[test]
fn corpus_score_sub_spans_chunk_path_returns_results() {
    let _guard = shared_lock();
    let storage = in_memory_storage();
    let corpus = Corpus::open(
        Arc::clone(&storage),
        EmbeddingModelConfig::Pretrained {
            provider: Box::new(DirectionalProvider),
        },
    )
    .expect("Corpus::open must succeed");

    // Use the SAME text as the query for source1 so the Unicode-scalar sum
    // lands on the same one-hot slot, giving cosine 1.0 for source1 and
    // cosine 0.0 for source2 (different slot, orthogonal).
    corpus
        .ingest("alpha alpha alpha", "source1", NOW_MS)
        .unwrap();
    corpus
        .ingest("omega omega omega", "source2", NOW_MS)
        .unwrap();

    let results = corpus.score_sub_spans("alpha alpha alpha", &["source1", "source2"], SubSpanBudget::DEFAULT);

    assert!(!results.scores.is_empty(), "score_sub_spans must return results for ingested sources");

    let score1 = *results.scores.get("source1").unwrap_or(&0.0);
    let score2 = *results.scores.get("source2").unwrap_or(&0.0);
    assert!(
        score1 > score2,
        "source1 (matching direction) must outscore source2; s1={score1}, s2={score2}"
    );
}
