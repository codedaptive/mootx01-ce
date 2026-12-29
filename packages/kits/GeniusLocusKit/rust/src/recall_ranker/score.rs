// score: the formula switch, one score per slot.
// Over 150 lines: one match over the formulas, which cannot be cut without a logic edit.

use crate::recall::RecallWeights;
use crate::recall_signal_budget::RecallSignalBudget;

use super::{
    evidence_bucket, normalised, rank_utility_terms, RankContext, RecallFormula, RecallRows, AGREEMENT_BONUS,
    LANE_RANK_KEYS, RATING_WEIGHT,
};

/// The formula switch: one score per slot.
pub fn score(rows: &RecallRows, ctx: &RankContext<'_>) -> Vec<f32> {
    let n = rows.count();
    let mut scores = vec![0.0f32; n];
    if n == 0 { return scores; }
    match ctx.formula {
        RecallFormula::Weighted => {
            let neutral = |_: &str| 1.0f32;
            let budget = ctx.budget.clone().unwrap_or_else(|| {
                RecallSignalBudget::resolve(&RecallWeights::UNIFORM, neutral, &std::collections::HashSet::new())
            });
            let w = ctx.lane_weight;
            let (sh_locus, sh_bm25, sh_hamming, sh_dense) = (w("locus"), w("bm25"), w("hamming"), w("dense"));
            let (sh_span, sh_cross) = (w("span"), w("cross"));
            let (sh_field_fit, sh_co_occur, sh_temporal, sh_graph, sh_preference) =
                (w("fieldFit"), w("coOccurrence"), w("temporal"), w("graph"), w("preference"));
            // The encoder columns are raw on the rows (NaN = not scored);
            // normalise them over the pool like the other columns.
            let span = normalised(&rows.span, n);
            let cross = normalised(&rows.cross, n);
            // Whether coOccurrence and temporal both steer at the neutral 1.0
            // weight: the matrix term is then the exact pre-steer expression.
            // The temporal column is read for explanation and never scored.
            let matrix_neutral = sh_co_occur == 1.0 && sh_temporal == 1.0;
            for (i, v) in scores.iter_mut().enumerate() {
                let matrix_term = if matrix_neutral {
                    let matrix_signal = rows.co_occurrence[i]
                        + RATING_WEIGHT * ctx.rating.get(i).copied().unwrap_or(0.0);
                    budget.matrix * matrix_signal
                } else {
                    sh_co_occur * budget.matrix * rows.co_occurrence[i]
                };
                let pinned_bonus = if ctx.pinned.get(i).copied().unwrap_or(false) { AGREEMENT_BONUS } else { 0.0 };
                *v = sh_locus   * budget.locus               * rows.locus[i]
                   + sh_bm25    * budget.bm25                * rows.bm25[i]
                   + sh_hamming * budget.vector * 0.5        * rows.vector[i]
                   + ctx.dense_discrimination_factor * sh_dense * budget.vector * 0.5 * rows.dense[i]
                   + sh_span  * budget.span  * span[i]
                   + sh_cross * budget.cross * cross[i]
                   + sh_field_fit * budget.field_fit * rows.field_fit[i]
                   + matrix_term
                   + sh_graph      * budget.graph      * rows.graph[i]
                   + sh_preference * budget.preference * rows.preference[i]
                   + budget.agreement * AGREEMENT_BONUS * rows.source_mask[i].count_ones() as f32 / 5.0
                   + pinned_bonus;
            }
        }
        RecallFormula::Raw => {
            scores.copy_from_slice(&rows.final_score[..n]);
        }
        RecallFormula::Discriminative => {
            for (i, v) in scores.iter_mut().enumerate() { *v = ctx.dense_discrimination_factor * rows.final_score[i]; }
        }
        RecallFormula::Rrf => {
            // f64 accumulation in lane order, one narrowing to f32.
            let k = ctx.parameters.get("k").copied().unwrap_or(60.0) as f64;
            let mut acc = vec![0.0f64; n];
            for lane in &ctx.rrf_lanes {
                let w = (ctx.lane_weight)(lane) as f64;
                if w == 0.0 { continue; }
                let Some(ranks) = rows.lane_rank.get(lane) else { continue };
                for (i, a) in acc.iter_mut().enumerate() {
                    if ranks[i] > 0 { *a += w * (1.0 / (k + ranks[i] as f64)); }
                }
            }
            for (i, v) in scores.iter_mut().enumerate() { *v = acc[i] as f32; }
        }
        RecallFormula::Lexical => {
            scores.copy_from_slice(&rows.bm25[..n]);
        }
        RecallFormula::LogBlend => {
            let penalty = ctx.parameters.get("bm25Penalty").copied().unwrap_or(0.55);
            let span = normalised(&rows.span, n);
            for (i, v) in scores.iter_mut().enumerate() {
                let similarity = rows.vector[i].max(0.0) + rows.dense[i].max(0.0) + span[i];
                *v = ((1.0 + similarity as f64).ln()) as f32 - penalty * rows.bm25[i];
            }
        }
        RecallFormula::RankConsensus => {
            let k = ctx.parameters.get("k").copied().unwrap_or(60.0);
            let b5 = ctx.parameters.get("bonusTop5").copied().unwrap_or(0.05);
            let b10 = ctx.parameters.get("bonusTop10").copied().unwrap_or(0.02);
            let b20 = ctx.parameters.get("bonusTop20").copied().unwrap_or(0.01);
            for lane in LANE_RANK_KEYS {
                let Some(ranks) = rows.lane_rank.get(lane) else { continue };
                for (i, v) in scores.iter_mut().enumerate() {
                    let r = ranks[i];
                    if r == 0 { continue; }
                    *v += 1.0 / (k + r as f32);
                    if r <= 5 { *v += b5; }
                    if r <= 10 { *v += b10; }
                    if r <= 20 { *v += b20; }
                }
            }
        }
        RecallFormula::CrossRerank => {
            // A scored row's logit is lifted above every unscored row's
            // final (in [0, 1] after normalisation) by the offset.
            let offset = 1_000.0f32;
            for (i, v) in scores.iter_mut().enumerate() {
                let logit = rows.cross[i];
                *v = if logit.is_nan() { rows.final_score[i] } else { offset + logit };
            }
        }
        RecallFormula::LogAgreement | RecallFormula::SoftOr | RecallFormula::SoftAnd => {
            // f64 arithmetic in lane order, one narrowing per row, so the fit
            // script's replay reproduces the same scores.
            let p = ctx.parameters.get("p").copied().unwrap_or(2.0) as f64;
            let terms = rank_utility_terms(rows, &ctx.parameters);
            for (i, v) in scores.iter_mut().enumerate() {
                let mut total = 0.0f64;
                for t in &terms[i] { total += t.weight; }
                let mut acc = 0.0f64;
                match ctx.formula {
                    RecallFormula::LogAgreement => {
                        for t in &terms[i] { acc += t.weight / total * t.utility.ln(); }
                        *v = acc as f32;
                    }
                    RecallFormula::SoftOr => {
                        for t in &terms[i] { acc += t.weight / total * t.utility.powf(p); }
                        *v = acc.powf(1.0 / p) as f32;
                    }
                    _ => {
                        for t in &terms[i] { acc += t.weight / total * (1.0 - t.utility).powf(p); }
                        *v = (1.0 - acc.powf(1.0 / p)) as f32;
                    }
                }
            }
        }
        RecallFormula::Evidence => {
            let mut acc = vec![0.0f64; n];
            for lane in LANE_RANK_KEYS {
                let w = ctx.parameters.get(&format!("w_{lane}")).copied().unwrap_or(0.0);
                if w <= 0.0 { continue; }
                let ranks = rows.lane_rank.get(lane);
                for (i, a) in acc.iter_mut().enumerate() {
                    let bucket = evidence_bucket(ranks.map_or(0, |r| r[i]));
                    if let Some(bits) = ctx.parameters.get(&format!("e_{lane}_{bucket}")) {
                        *a += w as f64 * *bits as f64;
                    }
                }
            }
            for (i, v) in scores.iter_mut().enumerate() { *v = acc[i] as f32; }
        }
    }
    scores
}
