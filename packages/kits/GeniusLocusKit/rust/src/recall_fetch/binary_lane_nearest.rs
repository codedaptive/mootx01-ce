// recall_fetch/binary_lane_nearest.rs — the binary lanes' nearest read, estate-wide or within a named
// scope.

use std::collections::HashSet;

use engram_lib::Engram;
use synapsekit::vector_store::VectorStore;

use crate::live_content_filter::LiveReadError;
use super::scoped_binary_nearest;
/// The binary lanes' nearest read (Lane A, Lane B). Without a scope it is the
/// store's resident index over the whole estate (`find_nearest_with_metric`).
/// Under a named scope it reads the scope's stored engrams at vector index 0
/// in one batched call (the read the Hamming back-fill makes) and ranks them
/// here (`scoped_binary_nearest`), so the lane's top `limit` is the scope's
/// own.
///
/// Cost: the scoped read is linear in the scope, the same order as the frame
/// scan that produced the scope; an estate-wide resident scan filtered
/// afterwards is cheaper per row but cannot return the scope's top-k without
/// reading past every out-of-scope row ahead of it.
///
/// Both reads drop CorpusKit-tombstoned content (`LiveContentFilter`): the
/// estate-wide read widens past tombstoned rows to fill `limit`; a scope loses
/// its tombstoned members before its rows are read and never widens.
pub(super) fn binary_lane_nearest(
    vs: &VectorStore,
    live: &crate::live_content_filter::LiveContentFilter,
    probe: &Engram,
    model_id: &str,
    limit: usize,
    metric: synapsekit::engine::metric::DenseMetric,
    scope: Option<&HashSet<String>>,
) -> Result<Vec<synapsekit::vector_store::VectorMatch>, LiveReadError> {
    let Some(scope) = scope else { return live.nearest(vs, probe, model_id, limit, metric) };
    if limit == 0 || scope.is_empty() { return Ok(Vec::new()); }
    let live_scope = live.live_scope(scope).map_err(LiveReadError::Tombstones)?;
    if live_scope.is_empty() { return Ok(Vec::new()); }
    let mut ids: Vec<String> = live_scope.into_iter().collect();
    ids.sort();
    let payloads = vs.vectors_for_item_ids(&ids, model_id, 0).map_err(LiveReadError::Vector)?;
    Ok(scoped_binary_nearest(probe, &payloads, model_id, metric, limit))
}
