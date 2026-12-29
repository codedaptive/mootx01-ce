use super::*;

// ---------------------------------------------------------------------------
// node_bundles
// ---------------------------------------------------------------------------

/// Per-node count-vector bundles for the bundle algebra
/// (bundle algebra and erasure,
/// estate node containment). The node is the
/// wing/room grouping: a room-level row (room non-empty) bundles the
/// drawers in that room, and a wing-level row (room == "") is the
/// merge of its rooms. `bundleKind` is "A" for the active centroid
/// and "B" for the departed accumulator. `counts` holds the 256
/// per-bit counts as little-endian UInt32 (1024 bytes) and `n` the
/// member count. Not append-only: Bundle A rows are rewritten on each
/// recompute and Bundle B rows on each departure.
pub(super) fn node_bundles_table() -> TableDeclaration {
    TableDeclaration {
        name: "node_bundles".to_string(),
        columns: vec![
            ColumnDeclaration::text("wing"),
            ColumnDeclaration::text("room"),
            ColumnDeclaration::text("bundleKind"),
            ColumnDeclaration::int("n"),
            ColumnDeclaration::blob("counts"),
            ColumnDeclaration::timestamp("updatedAt"),
        ],
        primary_key: vec![
            "wing".to_string(),
            "room".to_string(),
            "bundleKind".to_string(),
        ],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
