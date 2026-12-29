// codechi:test zit
use std::collections::HashMap;

use genius_locus_kit::recall_ranker::{self, RecallFormula};

use super::support::{context, neutral, rows};

#[test]
fn rrf_sums_each_weighted_lane_and_drops_a_zero_weight_lane() {
    let rows = rows();
    let empty = HashMap::new();
    let neutral_scores = recall_ranker::score(&rows, &context(RecallFormula::Rrf, &neutral, &empty, None));
    assert!((neutral_scores[0] - (1.0f64 / 61.0) as f32).abs() < 1e-7, "a: bm25 rank 1 only");
    assert!((neutral_scores[2] - (3.0f64 / 62.0) as f32).abs() < 1e-7, "c: rank 2 in three lanes");
    let no_bm25 = |key: &str| if key == "bm25" { 0.0 } else { 1.0 };
    let scores = recall_ranker::score(&rows, &context(RecallFormula::Rrf, &no_bm25, &empty, None));
    assert!(scores[0] == 0.0 && scores[3] == 0.0, "rows only the bm25 lane listed score nothing when it is excluded");
    assert!((scores[2] - (2.0f64 / 62.0) as f32).abs() < 1e-7);
}

/// Twin of Swift `rrfOverEveryRankedLane`: the union-best lane list (every
/// lane the rows carry a rank for) counts the span order too.
#[test]
fn rrf_over_every_ranked_lane_counts_the_span_order() {
    let rows = rows();
    let empty = HashMap::new();
    let mut ctx = context(RecallFormula::Rrf, &neutral, &empty, None);
    ctx.rrf_lanes = recall_ranker::LANE_RANK_KEYS.iter().map(|l| l.to_string()).collect();
    let scores = recall_ranker::score(&rows, &ctx);
    assert!((scores[0] - (1.0f64 / 61.0) as f32).abs() < 1e-7, "a: bm25 rank 1, no span row");
    assert!((scores[1] - (3.0f64 / 61.0) as f32).abs() < 1e-7, "b: rank 1 in hamming, dense and span");
    assert!((scores[2] - (4.0f64 / 62.0) as f32).abs() < 1e-7, "c: rank 2 in bm25, hamming, dense and span");
    assert!((scores[3] - (1.0f64 / 63.0) as f32).abs() < 1e-7, "d: bm25 rank 3 only");
    assert!(scores.iter().all(|s| *s > 0.0), "every ranked row scores under rrf: no lane list, no score");
}
