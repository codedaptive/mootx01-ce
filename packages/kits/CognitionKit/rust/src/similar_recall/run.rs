//! The similar-recall recipe's entry point.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::precise_matches;

use super::SimilarRecallOutput;

/// Probes the corpus engine's default float slot (the whole-record LSA lane) for
/// the `limit` nearest drawers. Hydrates them through `filter` and returns them in
/// lane order. `node_names` resolves each drawer's room name.
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    limit: usize,
    filter: Filter,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<SimilarRecallOutput, RecipeRunError> {
    let hits = coord
        .similar_recall(handle, query, limit, filter, now)
        .map_err(|e| SubstrateError::new("similar_recall", format!("{e:?}")))?;
    Ok(SimilarRecallOutput { matches: precise_matches(&hits, node_names) })
}
