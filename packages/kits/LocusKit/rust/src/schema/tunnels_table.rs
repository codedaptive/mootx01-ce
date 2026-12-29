use super::*;

// ---------------------------------------------------------------------------
// tunnels
// ---------------------------------------------------------------------------

/// Bitmap headroom mirrors the drawer convention: adjective_bitmap,
/// operational_bitmap, and provenance_bitmap each carry their assigned
/// low ranges with the high bits FREE. kind_id is the typed
/// TunnelKind vocabulary (default 1 = .references).
pub(super) fn tunnels_table() -> TableDeclaration {
    TableDeclaration {
        name: "tunnels".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("sourceWing"),
            ColumnDeclaration::text("sourceRoom"),
            ColumnDeclaration::text("sourceDrawerId").nullable(),
            ColumnDeclaration::text("targetWing"),
            ColumnDeclaration::text("targetRoom"),
            ColumnDeclaration::text("targetDrawerId").nullable(),
            ColumnDeclaration::text("label"),
            ColumnDeclaration::text("addedBy"),
            ColumnDeclaration::timestamp("filedAt"),
            ColumnDeclaration::timestamp("tombstonedAt").nullable(),
            ColumnDeclaration::text("removedByBatch").nullable(),
            ColumnDeclaration::new("kind_id", ColumnType::Int).with_default(TypedValue::Int(1)),
            ColumnDeclaration::bitmap("adjectiveBitmap"),
            ColumnDeclaration::bitmap("operationalBitmap"),
            ColumnDeclaration::bitmap("provenanceBitmap"),
            // Fractional-index sibling ordering for Parent tunnels
            // (node-tree integrity, NT-L5). REAL nullable; None for non-parent kinds.
            ColumnDeclaration::float("order_key").nullable(),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
