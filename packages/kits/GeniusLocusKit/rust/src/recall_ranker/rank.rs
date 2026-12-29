// rank: scores the rows, hands the scores to the selector, and writes the signal log when configured.

#[cfg(feature = "developer")]
use super::every_formula_scores;
#[cfg(feature = "developer")]
use super::write_log::write_log;
use super::{score, RankContext, RankedRow, RecallRows};

/// Rank the rows: score every slot with the context's formula, hand the
/// scores to `select` (slot indices in presentation order), write the signal
/// log when configured, and return the scores and the selected rows with
/// their final ranks. `techniques` are what the log scores beside the
/// selected formula: every formula of the library with its
/// resolved parameters and its proposal mask; read only when the log is
/// configured.
#[cfg_attr(not(feature = "developer"), allow(unused_variables))]
pub fn rank<F>(
    rows: &RecallRows, ctx: &RankContext<'_>, techniques: &[crate::recall_plan::RecallTechnique], select: F,
) -> (Vec<f32>, Vec<RankedRow>)
where
    F: FnOnce(&[f32]) -> Vec<usize>,
{
    let scores = score(rows, ctx);
    let selected = select(&scores);
    let ranked: Vec<RankedRow> = selected.iter().enumerate().map(|(position, index)| RankedRow {
        index: *index, id: rows.ids[*index].clone(), score: scores[*index], rank: position + 1,
    }).collect();
    #[cfg(feature = "developer")]
    if let Some(path) = ctx.log_path.as_deref() {
        let every = every_formula_scores(rows, ctx, techniques);
        write_log(path, rows, &scores, &ranked, ctx, &every);
    }
    (scores, ranked)
}
