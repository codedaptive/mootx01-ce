// write_log: the developer recall signal log's lines for one ranked recall.

use std::collections::HashMap;

use super::{RankContext, RankedRow, RecallFormula, RecallRows, LANE_RANK_KEYS, MAGNITUDE_KEYS};

/// The recall signal log: one line per slot, selected or not, with the
/// slot's final rank (0 when not returned). Written by the Ranker only.
#[cfg(feature = "developer")]
pub(super) fn write_log(
    path: &str, rows: &RecallRows, scores: &[f32], ranked: &[RankedRow], ctx: &RankContext<'_>,
    every: &[(RecallFormula, Vec<f32>, Vec<usize>)],
) {
    let mut selected_rank: HashMap<usize, usize> = HashMap::new();
    for row in ranked { selected_rank.insert(row.index, row.rank); }
    let empty = HashMap::new();
    let mut lines: Vec<String> = Vec::with_capacity(rows.count() + 1);
    let formulas: Vec<&str> = every.iter().map(|(f, _, _)| f.as_str()).collect();
    lines.push(crate::recall_signal_log::header(
        &ctx.query, ctx.log_run_id.as_deref(), ctx.formula.as_str(), ctx.scoring.log_name(), rows.count(),
        ctx.dense_discrimination_factor, &ctx.parameters, ctx.budget.as_ref(), ctx.lane_weight, &formulas));
    for i in 0..rows.count() {
        let id = &rows.ids[i];
        let mut ranks: HashMap<String, usize> = HashMap::new();
        for lane in LANE_RANK_KEYS {
            if let Some(r) = rows.lane_rank.get(lane).map(|v| v[i]) {
                if r > 0 { ranks.insert(lane.to_string(), r); }
            }
        }
        let magnitudes: Vec<(&str, f32)> = if rows.magnitudes.is_empty() { Vec::new() } else {
            MAGNITUDE_KEYS.iter().filter_map(|k| rows.magnitudes.get(*k).map(|v| (*k, v[i]))).collect()
        };
        let formula_scores: Vec<(&str, f32)> = every.iter().map(|(f, s, _)| (f.as_str(), s[i])).collect();
        let formula_ranks: Vec<(&str, usize)> = every.iter().map(|(f, _, r)| (f.as_str(), r[i])).collect();
        lines.push(crate::recall_signal_log::line(
            &ctx.query, id, selected_rank.get(&i).copied().unwrap_or(0), ctx.formula.as_str(), scores[i],
            rows.final_score[i], rows.locus[i], rows.bm25[i], rows.vector[i], rows.dense[i], rows.span[i], rows.cross[i],
            rows.field_fit[i], rows.co_occurrence[i], rows.temporal[i], rows.graph[i], rows.preference[i],
            rows.source_mask[i], &ranks, ctx.dense_signals.get(id).unwrap_or(&empty), &magnitudes,
            &formula_scores, &formula_ranks));
    }
    crate::recall_signal_log::append(path, &lines);
}
