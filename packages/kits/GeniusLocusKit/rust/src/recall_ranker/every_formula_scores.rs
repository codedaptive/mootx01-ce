// every_formula_scores: developer mode's score and rank of every technique over the same pool.

use super::{score, RankContext, RecallFormula, RecallRows};

/// Developer mode (ADR-034): every technique scored over the same pool, each
/// formula under its own resolved parameters (its defaults, the manifest
/// table, the Shape table), and each row's rank in that technique's own order
/// (score descending, id ascending, the replay's tie-break) over the rows in
/// the technique's proposal set: a row outside the set keeps
/// its score and ranks 0. Pure arithmetic over columns already on the rows.
pub fn every_formula_scores(
    rows: &RecallRows, ctx: &RankContext<'_>, techniques: &[crate::recall_plan::RecallTechnique],
) -> Vec<(RecallFormula, Vec<f32>, Vec<usize>)> {
    techniques.iter().map(|technique| {
        let formula = technique.formula;
        let other = RankContext {
            formula,
            parameters: technique.parameters.clone(),
            scoring: ctx.scoring,
            query: ctx.query.clone(),
            budget: ctx.budget.clone(),
            lane_weight: ctx.lane_weight,
            dense_discrimination_factor: ctx.dense_discrimination_factor,
            pinned: ctx.pinned.clone(),
            rating: ctx.rating.clone(),
            rrf_lanes: ctx.rrf_lanes.clone(),
            log_path: None,
            log_run_id: None,
            dense_signals: ctx.dense_signals,
        };
        let scores = score(rows, &other);
        let mut order: Vec<usize> = (0..rows.count()).filter(|&i| technique.proposes(i, rows)).collect();
        order.sort_by(|&a, &b| {
            scores[b].partial_cmp(&scores[a]).unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| rows.ids[a].cmp(&rows.ids[b]))
        });
        let mut ranks = vec![0usize; rows.count()];
        for (position, &index) in order.iter().enumerate() { ranks[index] = position + 1; }
        (formula, scores, ranks)
    }).collect()
}
