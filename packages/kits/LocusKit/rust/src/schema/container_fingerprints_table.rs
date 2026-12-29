use super::*;

// ---------------------------------------------------------------------------
// container_fingerprints
// ---------------------------------------------------------------------------

/// Per-container OR-reductions of the three bitmap fields, the pruning
/// fingerprints of spec section 11.5 that recall filter ordering
/// (section 7.9.4 step 1) tests before any per-row scan. A room-level
/// row (room non-empty) holds the OR of every active drawer's bitmaps
/// in that room; a wing-level row (room == "") is the OR of its
/// rooms. The OR is monotone, so a capture ORs the new row's bits in
/// incrementally; bit-clearing mutations leave the row a sound
/// over-approximation until a periodic rebuild tightens it (extra set
/// bits never prune a container that holds a match, they only forgo a
/// prune). Not append-only.
pub(super) fn container_fingerprints_table() -> TableDeclaration {
    TableDeclaration {
        name: "container_fingerprints".to_string(),
        columns: vec![
            ColumnDeclaration::text("wing"),
            ColumnDeclaration::text("room"),
            ColumnDeclaration::bitmap("adjectiveOR"),
            ColumnDeclaration::bitmap("operationalOR"),
            ColumnDeclaration::bitmap("provenanceOR"),
            ColumnDeclaration::timestamp("updatedAt"),
            // AND-reduction aggregate for operational bits (v11).
            // Default -1 is the AND identity; rebuildAll (called at estate
            // open) tightens it to the true AND of all active drawers in
            // the room.  Used by distillItemsSweep to skip rooms where
            // every active drawer already has bit 19 set.
            ColumnDeclaration::new("operationalAND", persistence_kit::types::ColumnType::Bitmap)
                .with_default(TypedValue::Bitmap(-1)),
        ],
        primary_key: vec!["wing".to_string(), "room".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
