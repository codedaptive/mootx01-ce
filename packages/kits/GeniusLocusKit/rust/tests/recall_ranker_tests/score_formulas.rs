// codechi:test zit
use std::collections::HashMap;

use genius_locus_kit::recall_ranker::{self, RecallFormula};

use super::support::{context, neutral, order, rows};

#[test]
fn raw_and_discriminative() {
    let rows = rows();
    let empty = HashMap::new();
    let raw = recall_ranker::score(&rows, &context(RecallFormula::Raw, &neutral, &empty, None));
    assert_eq!(raw, rows.final_score);
    let mut ctx = context(RecallFormula::Discriminative, &neutral, &empty, None);
    ctx.dense_discrimination_factor = 0.5;
    let disc = recall_ranker::score(&rows, &ctx);
    assert_eq!(disc, raw.iter().map(|v| v * 0.5).collect::<Vec<f32>>());
}

#[test]
fn lexical_and_log_blend() {
    let rows = rows();
    let empty = HashMap::new();
    let lexical = recall_ranker::score(&rows, &context(RecallFormula::Lexical, &neutral, &empty, None));
    assert_eq!(order(&lexical, &rows), ["a", "c", "d", "b"]);
    let blend = recall_ranker::score(&rows, &context(RecallFormula::LogBlend, &neutral, &empty, None));
    assert_eq!(order(&blend, &rows), ["b", "c", "d", "a"], "b: every similarity lane; a: keywords only, penalised");
    assert!((blend[1] - (4.0f64).ln() as f32).abs() < 1e-6);
    let mut harsher = context(RecallFormula::LogBlend, &neutral, &empty, None);
    harsher.parameters.insert("bm25Penalty".into(), 5.0);
    let scores = recall_ranker::score(&rows, &harsher);
    assert!(scores[0] < scores[3], "a larger penalty pushes the strongest keyword row below the weaker one");
}

#[test]
fn rank_consensus_rewards_rows_many_lanes_place_high() {
    let rows = rows();
    let empty = HashMap::new();
    let scores = recall_ranker::score(&rows, &context(RecallFormula::RankConsensus, &neutral, &empty, None));
    assert_eq!(order(&scores, &rows), ["c", "b", "a", "d"]);
    assert!((scores[2] - 4.0 * (1.0 / 62.0 + 0.08)).abs() < 1e-5);
}

#[test]
fn cross_rerank_lifts_scored_rows_above_unscored_rows() {
    let mut rows = rows();
    rows.cross[0] = -1.5;
    rows.cross[2] = 2.25;
    let empty = HashMap::new();
    let scores = recall_ranker::score(&rows, &context(RecallFormula::CrossRerank, &neutral, &empty, None));
    assert_eq!(order(&scores, &rows), ["c", "a", "b", "d"]);
}

#[test]
fn weighted_with_uniform_budget_is_the_column_sum_plus_the_agreement_bonus() {
    let rows = rows();
    let empty = HashMap::new();
    let scores = recall_ranker::score(&rows, &context(RecallFormula::Weighted, &neutral, &empty, None));
    // Span normalises over the pool to b 1.0, c 2/3, a and d 0; cross is unscored and reads 0.
    // c: 0.25×0.5 + 0.125×0.5 + 0.125×0.5 + 0.25×(2/3) + 0.05 × 3/5 ≈ 0.4467; b 0.52; a 0.26; d 0.06.
    let expected_c: f32 = 0.25 * 0.5 + 0.125 * 0.5 + 0.125 * 0.5 + 0.25 * (0.6 / 0.9) + 0.05 * 3.0 / 5.0;
    assert!((scores[2] - expected_c).abs() < 1e-6);
    assert_eq!(order(&scores, &rows), ["b", "c", "a", "d"], "the span column lifts b above c");
    // The span term rides its lane key: at weight 0 the pre-span sum returns.
    let no_span = |key: &str| if key == "span" { 0.0 } else { 1.0 };
    let scores = recall_ranker::score(&rows, &context(RecallFormula::Weighted, &no_span, &empty, None));
    let expected_c_no_span: f32 = 0.25 * 0.5 + 0.125 * 0.5 + 0.125 * 0.5 + 0.05 * 3.0 / 5.0;
    assert!((scores[2] - expected_c_no_span).abs() < 1e-6);
    assert_eq!(order(&scores, &rows), ["c", "b", "a", "d"]);
}
