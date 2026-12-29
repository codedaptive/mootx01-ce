//! The shaped-recall entry point.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::RecallShape;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::precise_matches;

use super::run_session_hybrid::run_session_hybrid;
use super::{balanced_union_best_request, ShapedRecallOutput};

/// Recall `query` with the named RecallShape `preset` applied, returning up to
/// `limit` matches in fused rank order. A recall failure propagates as
/// `RecipeRunError::Substrate`.
///
/// - `preset`: a name from `RecallShape::PRESET_NAMES`. `"balanced"` and any
///   unknown name resolve to no shape, which is unsteered `.unionBest` recall.
///   The ARIA tool surface validates names at its boundary. This recipe does not
///   fail on a bad name.
/// - `filter`: the orthogonal ADJECTIVE constraint. It filters and does not rank.
/// - `frontier_k`: optional candidate-pool depth override. `None` uses the engine
///   default `min(max(limit × 4, 64), 256)`. The GLK engine clamps to `[64, 256]`.
///   The `session_hybrid` path ignores it, because that path builds its own request.
/// - `now`: the caller's clock in epoch milliseconds, passed to GLK
///   `recall_scored` on both the shaped and the `session_hybrid` path. GLK uses it
///   for cross-encoder idle release, lane dispatch and the fetch-cache window.
// AriaMcpKit calls it positionally as `run_shaped_recall` (rust/src/recipe_tools/execute_shaped_recall_typed.rs); a parameter struct would change that cross-kit API.
#[allow(clippy::too_many_arguments)]
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    preset: &str,
    filter: Filter,
    limit: usize,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
    frontier_k: Option<usize>,
) -> Result<ShapedRecallOutput, RecipeRunError> {
    // Resolve the preset name to its shape. "balanced" and unknown names give
    // None, so the recall runs unsteered and the echo reports "balanced".
    let shape: Option<RecallShape> = RecallShape::preset(preset);
    let applied_preset = if RecallShape::PRESET_NAMES.contains(&preset) {
        preset.to_string()
    } else {
        "balanced".to_string()
    };

    // session_hybrid: run the shaped recall with the preset's lane weights, then
    // apply SessionHybridFusion's temporal-window and speaker-aware boosts as a
    // secondary sort key.
    if preset == "session_hybrid" {
        return run_session_hybrid(
            coord,
            handle,
            query,
            shape,
            filter,
            limit,
            now,
            node_names,
        );
    }

    // Recall in `.unionBest` / `.matrixAware`. That is the only mode that activates
    // the full weighted column set the preset roster steers. `.full` hydration gives
    // each hit its body. A `None` shape leaves fusion uniform.
    let mut request = balanced_union_best_request(query, filter, limit, frontier_k, None, "recall_shaped");
    request.recall_shape = shape;
    let result = coord
        .recall_scored(handle, request, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // Project each hit to a PreciseMatch, keeping the fused rank order.
    // `score.final_score` is the fused score.
    Ok(ShapedRecallOutput {
        matches: precise_matches(&result.hits, node_names),
        applied_preset,
        selected_signal_result: None,
        read_receipt: None,
    })
}
