// brain/anomaly_flag_sweep/resolve_room_names.rs — parent node ids resolved to
// their (wing, room).

use locus_kit::estate::Estate;
use std::collections::{BTreeMap, BTreeSet};

/// Parent node id (a room or a chest) → (wing, room) through the estate's
/// node store; drawers whose room cannot be resolved are skipped (an
/// estate opened without a node tree). `pub(crate)` so
/// `EstateCoordinator::reanchor_at` can resolve a drawer's pre-move
/// container before calling `Estate::reanchor_at`.
pub(crate) fn resolve_room_names<'a>(
    estate: &Estate,
    parent_ids: impl Iterator<Item = &'a str>,
) -> BTreeMap<String, (String, String)> {
    let ids: Vec<String> = parent_ids.map(str::to_string).collect::<BTreeSet<_>>().into_iter().collect();
    estate.resolve_drawer_node_names(&ids).unwrap_or_default()
}
