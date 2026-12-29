//! Shared setup for the Ranker suites: the four hand-built rows, the neutral
//! lane weight, the rank context builders and the score-order reader.

use std::collections::HashMap;

use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::recall_ranker::{RankContext, RecallFormula, RecallRows};

/// Four rows: `a` strong on bm25 only, `b` strong on the similarity lanes
/// (vector, dense, span), `c` listed by every lane mid-table, `d` a
/// lexical-only tail row.
pub(super) fn rows() -> RecallRows {
    let mut rows = RecallRows::new(vec!["a".into(), "b".into(), "c".into(), "d".into()]);
    rows.bm25 = vec![1.0, 0.0, 0.5, 0.2];
    rows.vector = vec![0.0, 1.0, 0.5, 0.0];
    rows.dense = vec![0.0, 1.0, 0.5, 0.0];
    rows.final_score = vec![1.0, 1.0, 0.5, 0.2];
    rows.source_mask = vec![1 << 2, (1 << 3) | (1 << 4), (1 << 2) | (1 << 3) | (1 << 4), 1 << 2];
    let one = |pairs: &[(&str, usize)]| -> HashMap<String, usize> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    };
    rows.record_lane("bm25", &one(&[("a", 1), ("c", 2), ("d", 3)]), true);
    rows.record_lane("hamming", &one(&[("b", 1), ("c", 2)]), true);
    rows.record_lane("dense", &one(&[("b", 1), ("c", 2)]), true);
    rows.span = vec![f32::NAN, 0.9, 0.6, f32::NAN];
    let span = rows.span.clone();
    rows.record_lane_order("span", &span);
    rows
}

pub(super) fn neutral(_: &str) -> f32 { 1.0 }

pub(super) fn context<'a>(formula: RecallFormula, lane_weight: &'a dyn Fn(&str) -> f32,
               dense_signals: &'a HashMap<String, HashMap<String, f32>>, log_path: Option<String>) -> RankContext<'a> {
    RankContext {
        formula, parameters: formula.default_parameters(), scoring: GLKRecallScoring::MatrixAware,
        query: "q".into(), budget: None, lane_weight, dense_discrimination_factor: 1.0,
        pinned: Vec::new(), rating: Vec::new(),
        rrf_lanes: vec!["bm25".into(), "hamming".into(), "dense".into()], log_path, log_run_id: Some("run-7".into()),
        dense_signals,
    }
}

pub(super) fn order(scores: &[f32], rows: &RecallRows) -> Vec<String> {
    let mut idx: Vec<usize> = (0..rows.count()).collect();
    idx.sort_by(|a, b| scores[*b].partial_cmp(&scores[*a]).unwrap().then_with(|| rows.ids[*a].cmp(&rows.ids[*b])));
    idx.iter().map(|i| rows.ids[*i].clone()).collect()
}

pub(super) fn with_params<'a>(formula: RecallFormula, parameters: HashMap<String, f32>,
                   empty: &'a HashMap<String, HashMap<String, f32>>) -> RankContext<'a> {
    let mut ctx = context(formula, &neutral, empty, None);
    ctx.parameters = parameters;
    ctx
}
