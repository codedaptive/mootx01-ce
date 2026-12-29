use std::collections::HashMap;

use crate::api_payloads::{CompactEdge, GraphEdgePayload, topology_epoch_seconds};

/// Map the stored per-object edges to compact index-pair edges, returning them
/// with the shared epoch origin their `born`/`dead` offsets are measured from.
pub(super) fn compact_edges(
    live_edges: &[GraphEdgePayload],
    id_to_idx: &HashMap<String, usize>,
) -> (Vec<CompactEdge>, Option<i64>) {
    // One shared epoch origin turns 10-digit timestamps into small offsets,
    // keeping truthful 70k-edge replay inside the 5 MB payload ceiling.
    let edge_time_origin = live_edges.iter()
        .flat_map(|e| [
            topology_epoch_seconds(e.created_ts.as_deref()),
            topology_epoch_seconds(e.tombstoned_ts.as_deref()),
        ])
        .flatten()
        .min();

    // Edges whose endpoints are not in the node set are dropped (safety guard
    // against snapshot inconsistency between node and edge lists).
    (live_edges.iter().filter_map(|e| {
        let si = id_to_idx.get(&e.source)?;
        let ti = id_to_idx.get(&e.target)?;
        Some(CompactEdge {
            si: *si,
            ti: *ti,
            w: e.weight,
            et: CompactEdge::edge_type_ordinal(&e.edge_type),
            born: topology_epoch_seconds(e.created_ts.as_deref())
                .and_then(|t| edge_time_origin.map(|origin| t - origin)),
            dead: topology_epoch_seconds(e.tombstoned_ts.as_deref())
                .and_then(|t| edge_time_origin.map(|origin| t - origin)),
        })
    }).collect(), edge_time_origin)
}
