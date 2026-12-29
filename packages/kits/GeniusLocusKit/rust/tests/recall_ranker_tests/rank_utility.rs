// codechi:test rit
use std::collections::HashMap;

use genius_locus_kit::recall_ranker::{self, RecallFormula};

use super::support::{context, neutral, order, rows, with_params};

/// Twin of Swift `rankUtilityFormulas`: N = 4, u(1) = 0.875, u(2) = 0.625,
/// u(3) = 0.375, the worst 0.125; default lanes bm25, dense, span, cross.
#[test]
fn rank_utility_formulas_read_the_participating_lanes() {
    let rows = rows();
    let empty = HashMap::new();
    let agreement = recall_ranker::score(&rows, &context(RecallFormula::LogAgreement, &neutral, &empty, None));
    assert!((agreement[0] - 0.875f64.ln() as f32).abs() < 1e-6, "a: one lane at rank 1");
    assert!((agreement[1] - 0.875f64.ln() as f32).abs() < 1e-6, "b: two lanes at rank 1 agree");
    assert!((agreement[2] - 0.625f64.ln() as f32).abs() < 1e-6);
    assert!((agreement[3] - 0.375f64.ln() as f32).abs() < 1e-6);
    assert_eq!(order(&agreement, &rows), ["a", "b", "c", "d"]);
    let soft_or = recall_ranker::score(&rows, &context(RecallFormula::SoftOr, &neutral, &empty, None));
    let soft_and = recall_ranker::score(&rows, &context(RecallFormula::SoftAnd, &neutral, &empty, None));
    for (i, u) in [0.875f32, 0.875, 0.625, 0.375].iter().enumerate() {
        assert!((soft_or[i] - u).abs() < 1e-6, "agreeing lanes: the power mean is the utility");
        assert!((soft_and[i] - u).abs() < 1e-6);
    }
}

#[test]
fn rank_utility_missing_lanes_count_worst_at_missing_one() {
    let rows = rows();
    let empty = HashMap::new();
    let mut parameters = RecallFormula::LogAgreement.default_parameters();
    parameters.insert("missing".into(), 1.0);
    let agreement = recall_ranker::score(&rows, &with_params(RecallFormula::LogAgreement, parameters.clone(), &empty));
    assert!((agreement[0] - ((0.875f64.ln() + 3.0 * 0.125f64.ln()) / 4.0) as f32).abs() < 1e-6);
    assert!((agreement[2] - ((3.0 * 0.625f64.ln() + 0.125f64.ln()) / 4.0) as f32).abs() < 1e-6);
    assert_eq!(order(&agreement, &rows), ["c", "b", "a", "d"], "three mid ranks beat one top rank with three misses");
    parameters.insert("p".into(), 2.0);
    let soft_or = recall_ranker::score(&rows, &with_params(RecallFormula::SoftOr, parameters.clone(), &empty));
    assert!((soft_or[0] - 0.203125f64.sqrt() as f32).abs() < 1e-6);
    assert!((soft_or[1] - 0.625).abs() < 1e-6);
    assert_eq!(order(&soft_or, &rows), ["b", "c", "a", "d"], "two top ranks carry the OR");
    let soft_and = recall_ranker::score(&rows, &with_params(RecallFormula::SoftAnd, parameters, &empty));
    assert!((soft_and[0] - (1.0 - 0.578125f64.sqrt()) as f32).abs() < 1e-6);
    assert!((soft_and[2] - (1.0 - 0.296875f64.sqrt()) as f32).abs() < 1e-6);
    assert_eq!(order(&soft_and, &rows), ["c", "b", "a", "d"], "the weakest lane decides the AND");
}

#[test]
fn rank_utility_floor_for_a_row_no_participating_lane_ranked() {
    let rows = rows();
    let empty = HashMap::new();
    let only_cross: HashMap<String, f32> = [("w_cross".to_string(), 1.0), ("missing".to_string(), 0.0)].into_iter().collect();
    let agreement = recall_ranker::score(&rows, &with_params(RecallFormula::LogAgreement, only_cross.clone(), &empty));
    let soft_or = recall_ranker::score(&rows, &with_params(RecallFormula::SoftOr, only_cross.clone(), &empty));
    let soft_and = recall_ranker::score(&rows, &with_params(RecallFormula::SoftAnd, only_cross, &empty));
    for i in 0..rows.count() {
        assert!((agreement[i] - 0.125f64.ln() as f32).abs() < 1e-6);
        assert!((soft_or[i] - 0.125).abs() < 1e-6);
        assert!((soft_and[i] - 0.125).abs() < 1e-6);
    }
}

#[test]
fn evidence_sums_each_lanes_learned_bits_for_the_rank_bucket() {
    let rows = rows();
    let empty = HashMap::new();
    let buckets: Vec<usize> = [0, 1, 3, 5, 10, 20, 50, 51, 400].iter().map(|r| recall_ranker::evidence_bucket(*r)).collect();
    assert_eq!(buckets, [7, 0, 1, 2, 3, 4, 5, 6, 6]);
    let mut table = RecallFormula::Evidence.default_parameters();
    for (k, v) in [("w_bm25", 2.0), ("e_bm25_0", 2.0), ("e_bm25_1", 1.0), ("e_dense_0", 3.0), ("e_span_0", 1.0), ("e_span_7", -1.0)] {
        table.insert(k.to_string(), v);
    }
    let scores = recall_ranker::score(&rows, &with_params(RecallFormula::Evidence, table, &empty));
    assert_eq!(scores, [3.0, 4.0, 2.0, 1.0], "a: 2×2 − 1; b: 3 + 1; c: 2×1; d: 2×1 − 1");
    assert_eq!(order(&scores, &rows), ["b", "a", "c", "d"]);
}

#[test]
fn rank_utility_formulas_read_cross_only_at_a_positive_weight() {
    let none = HashMap::new();
    let no_cross: HashMap<String, f32> = [("w_cross".to_string(), 0.0)].into_iter().collect();
    assert!(RecallFormula::Evidence.reads_cross(&RecallFormula::Evidence.default_parameters()));
    assert!(!RecallFormula::SoftOr.reads_cross(&no_cross));
    assert!(RecallFormula::CrossRerank.reads_cross(&none));
    assert!(!RecallFormula::Weighted.reads_cross(&none));
}

/// Twin of Swift `aLaneRankPastThePoolIsTheWorstUtility`.
#[test]
fn a_lane_rank_past_the_pool_is_the_worst_utility() {
    let mut rows = rows();
    // d is listed by the lexical lane alone; a position deep in the
    // depth-1000 list is past the four-row pool.
    rows.lane_rank.get_mut("bm25").expect("bm25 lane")[3] = 999;
    let empty: HashMap<String, HashMap<String, f32>> = HashMap::new();
    let agreement = recall_ranker::score(&rows, &context(RecallFormula::LogAgreement, &neutral, &empty, None));
    assert!(agreement[3].is_finite(), "logAgreement is finite for a rank past the pool");
    assert!((agreement[3] as f64 - (0.5f64 / 4.0).ln()).abs() < 1e-5, "the worst utility, 0.5 / n");
    let soft_and = recall_ranker::score(&rows, &context(RecallFormula::SoftAnd, &neutral, &empty, None));
    assert!(soft_and[3].is_finite() && (0.0..=1.0).contains(&soft_and[3]));
}
