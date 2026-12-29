//! The walk-recall escalation ladder's entry point.

use genius_locus_kit::{EstateCoordinator, handle::EstateHandle};
use locus_kit::filter::Filter;
use std::collections::HashMap;

use crate::precise_recall::{run as run_precise_recall, DEFAULT_POOL as STAGE2_DEFAULT_POOL};
use crate::shaped_recall::{run as run_shaped, ShapedRecallOutput};

use super::{
    is_confident, WalkRecallOutcome, WalkStage, STAGE1_POOL, STAGE1_PRESET, STAGE2_COMPOSITION,
};

// MARK: - Entry point

/// Run the walk-recall escalation ladder.
///
/// Stage 1 (ShapedRecall with session_hybrid, pool 20) runs first. If its top gap is
/// at least STOP_THRESHOLD, the result is returned at once (`stopped_early: true`).
/// Otherwise Stage 2 (PreciseRecall with hamming+text) runs, and its result is
/// returned (`stopped_early: false`).
///
/// # Parameters
///
/// - `coord`:      the estate coordinator.
/// - `handle`:     the estate to recall against.
/// - `query`:      the search query text (drives BM25 + vector).
/// - `filter`:     the recall filter.
/// - `limit`:      how many ranked matches to return.
/// - `now`:        telemetry instant. Not used in ranking.
/// - `node_names`: the node-name map (room display names).
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    now: i64,
    node_names: &HashMap<String, (String, String)>,
) -> Result<WalkRecallOutcome, crate::error::RecipeRunError> {
    // MARK: Stage 1, ShapedRecall with the session_hybrid preset.
    //
    // Pass max(limit, STAGE1_POOL) as the limit. shaped_recall::run uses it as the
    // return cap, so the candidate pool is at least STAGE1_POOL wide.
    let stage1_limit = limit.max(STAGE1_POOL);
    let stage1_out: ShapedRecallOutput =
        run_shaped(coord, handle, query, STAGE1_PRESET, filter.clone(), stage1_limit, now, node_names, None)?;

    // Collect the Stage 1 scores for the stop test. The shaped_recall call routes
    // through the GLK verb surface (B-1).
    let stage1_scores: Vec<f64> = stage1_out.matches.iter().map(|m| m.score).collect();

    // MARK: Stop criterion — topGap ≥ STOP_THRESHOLD (0.25).
    if is_confident(&stage1_scores) {
        let matches = stage1_out.matches.into_iter().take(limit).collect();
        return Ok(WalkRecallOutcome {
            matches,
            stage: WalkStage::Stage1SessionHybrid,
            stopped_early: true,
        });
    }

    // MARK: Stage 2, PreciseRecall with the hamming+text composition.
    // Reached only when Stage 1 is not confident.
    let stage2_matches = run_precise_recall(
        coord,
        handle,
        query,
        filter,
        limit,
        STAGE2_DEFAULT_POOL,
        Some(STAGE2_COMPOSITION),
        now,
        node_names,
    )?;

    Ok(WalkRecallOutcome {
        matches: stage2_matches,
        stage: WalkStage::Stage2PreciseHamming,
        stopped_early: false,
    })
}
