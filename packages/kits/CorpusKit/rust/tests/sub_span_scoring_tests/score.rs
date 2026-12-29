// codechi:test zit
// Past 150 lines: the §3-§5 cases of score(), its empty fast paths, the provider without a float lane and the sub-span rescue fixture.
use super::*;

// ── §3: score() — empty-input fast-path ──────────────────────────────────────

#[test]
fn score_empty_query_yields_empty_map() {
    let provider = ThrowingFloatProvider;
    let source = MapContentSource::new(vec![("a", "hello world")]);
    let result = sub_span_scoring::score("", &["a"], &source, &provider, 4, 0, SubSpanBudget::DEFAULT);
    assert!(result.scores.is_empty(), "empty query must return empty map without calling provider");
}

#[test]
fn score_empty_candidate_ids_yields_empty_map() {
    let provider = ThrowingFloatProvider;
    let source = MapContentSource::new(vec![("a", "hello world")]);
    let result = sub_span_scoring::score("hello", &[], &source, &provider, 4, 0, SubSpanBudget::DEFAULT);
    assert!(result.scores.is_empty(), "empty candidateIDs must return empty map without calling source");
}

// ── §4: score() — provider without float lane ─────────────────────────────────

#[test]
fn score_throwing_provider_yields_empty_map() {
    let provider = ThrowingFloatProvider;
    let source = MapContentSource::new(vec![
        ("doc1", "this is a document"),
        ("doc2", "another document here"),
    ]);
    let result = sub_span_scoring::score(
        "document",
        &["doc1", "doc2"],
        &source,
        &provider,
        4,
        0,
        SubSpanBudget::DEFAULT,
    );
    assert!(result.scores.is_empty(), "provider without float lane must return empty outcome; got {result:?}");
}

// ── §5: Sub-span rescue fixture ───────────────────────────────────────────────

/// The 1.0.x scenario: whole-doc cosine fails to separate the true answer
/// from distractors, but sub-span max-cosine ranks it first.
///
/// Fixture design:
///   - Provider: `FirstTokenRoutingProvider`
///     • text starting with "target" → vec_A = [1.0, 0.0]
///     • other text → vec_B = [0.0, 1.0]
///   - Query: "target" → vec_A
///   - True answer: "noise noise noise noise target target target target"
///     • window=4, overlap=0: window 1 = "target target target target" → vec_A
///     → max-cosine = 1.0
///   - Distractor: "noise noise noise noise noise noise noise noise"
///     → all windows → vec_B → max-cosine = cosine(A,B)=0 → norm 0.5
#[test]
fn score_sub_span_rescue_ranks_true_answer_first() {
    let provider = FirstTokenRoutingProvider;
    let source = MapContentSource::new(vec![
        (
            "true_answer",
            "noise noise noise noise target target target target",
        ),
        (
            "distractor1",
            "noise noise noise noise noise noise noise noise",
        ),
        (
            "distractor2",
            "noise noise noise noise noise noise noise noise",
        ),
    ]);

    let results = sub_span_scoring::score(
        "target",
        &["true_answer", "distractor1", "distractor2"],
        &source,
        &provider,
        4, // window=4
        0, // overlap=0
        SubSpanBudget::DEFAULT,
    );

    // All three must appear in the map.
    let true_score = *results.scores.get("true_answer").expect("true_answer must be scored");
    let dist_score1 = *results.scores.get("distractor1").expect("distractor1 must be scored");
    let dist_score2 = *results.scores.get("distractor2").expect("distractor2 must be scored");

    // True answer must outscore distractors.
    assert!(
        true_score > dist_score1,
        "true_answer ({true_score}) must outscore distractor1 ({dist_score1})"
    );
    assert!(
        true_score > dist_score2,
        "true_answer ({true_score}) must outscore distractor2 ({dist_score2})"
    );

    // Exact score assertions: true_answer = 1.0, distractors = 0.5.
    assert!(
        (true_score - 1.0).abs() < 0.001,
        "true_answer sub-span cosine must normalize to 1.0; got {true_score}"
    );
    assert!(
        (dist_score1 - 0.5).abs() < 0.001,
        "distractor1 cosine 0.0 must normalize to 0.5; got {dist_score1}"
    );
}

#[test]
fn score_absent_candidate_is_omitted() {
    let provider = FirstTokenRoutingProvider;
    let source = MapContentSource::new(vec![("present", "target target")]);
    let results = sub_span_scoring::score(
        "target",
        &["present", "absent_id"],
        &source,
        &provider,
        4,
        0,
        SubSpanBudget::DEFAULT,
    );
    assert!(results.scores.contains_key("present"), "present candidate must be scored");
    assert!(
        !results.scores.contains_key("absent_id"),
        "absent candidate must be omitted (implicit 0.0)"
    );
}

#[test]
fn score_uses_effective_dense_text() {
    // Record whose `text` is "noise content" (→ vec_B) but
    // `dense_composition_text` is "target enrichment" (→ vec_A).
    // Sub-span scoring uses `effective_dense_text()` = "target enrichment",
    // so the score must be 1.0 (cosine vec_A, vec_A normalized).
    let record = CorpusContentRecord {
        id: "dual_text".to_string(),
        revision: 1,
        digest: content_digest("noise content"),
        text: "noise content".to_string(),
        filed_at_millis: 1_000,
        dense_composition_text: Some("target enrichment".to_string()),
        ssc_facts: None, // supplied by GLK layer (schema 19)
    };
    let source = MapContentSource::new(vec![]).with_record(record);
    let provider = FirstTokenRoutingProvider;

    let results = sub_span_scoring::score(
        "target",
        &["dual_text"],
        &source,
        &provider,
        4,
        0,
        SubSpanBudget::DEFAULT,
    );
    let score = *results.scores.get("dual_text").expect("dual_text must be scored");
    assert!(
        (score - 1.0).abs() < 0.001,
        "effective_dense_text must be used; expected score 1.0, got {score}"
    );
}
