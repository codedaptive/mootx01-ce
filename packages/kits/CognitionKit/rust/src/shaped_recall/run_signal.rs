//! The explicit stored-signal recipe.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::signal_read::SignalReadRequest;
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::signal_matches;

use super::ShapedRecallOutput;

/// Explicit stored-signal recipe. Preserves the selected lane's receipt and
/// source evidence without entering the preset/fusion route. Each projected
/// match's `room` is the room display name `node_names` holds for the item's
/// parent node id, `""` when the id is absent; the selected signal result's
/// items keep the raw parent node id. `now` (epoch milliseconds) is forwarded to
/// GLK `query_signal`, which discards it.
pub fn run_signal(
    coord: &EstateCoordinator, handle: &EstateHandle, request: SignalReadRequest,
    now: i64, node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<ShapedRecallOutput, RecipeRunError> {
    let result = coord.query_signal(handle, request, now)
        .map_err(|e| SubstrateError::new("query_signal", format!("{e:?}")))?;
    Ok(ShapedRecallOutput {
        matches: signal_matches(&result, node_names),
        applied_preset: String::new(),
        read_receipt: Some(result.read_receipt.clone()), selected_signal_result: Some(result),
    })
}
