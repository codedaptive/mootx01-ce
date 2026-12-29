use super::*;

// ---------------------------------------------------------------------------
// associations
// ---------------------------------------------------------------------------

/// Association persistence per cookbook §2.4. The
/// edge-shaped sibling of `tunnels`: source + target endpoints (wing +
/// room + optional drawer id), three Int64 bitmap columns, and the
/// soft-delete reservation. Two differences from `tunnels`: there is no
/// `kind_id` (an association carries no typed-relationship vocabulary — all
/// semantics live in operationalBitmap, cookbook §2.4), and the lattice
/// anchor (cookbook §2.7 / I-16) is stored as the same four columns drawers
/// and proposals use — udcCode TEXT NOT NULL DEFAULT '' + udcFacets +
/// wikidataQID + wikidataQidsSecondary; `add_association` rejects an empty
/// anchor before insert. No generated columns — like `tunnels`, the edge
/// endpoints are the indexed query paths.
pub(super) fn associations_table() -> TableDeclaration {
    TableDeclaration {
        name: "associations".to_string(),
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
            ColumnDeclaration::new("udcCode", ColumnType::Text)
                .with_default(TypedValue::Text(String::new())),
            ColumnDeclaration::text("udcFacets").nullable(),
            ColumnDeclaration::text("wikidataQID").nullable(),
            ColumnDeclaration::text("wikidataQidsSecondary").nullable(),
            ColumnDeclaration::bitmap("adjectiveBitmap"),
            ColumnDeclaration::bitmap("operationalBitmap"),
            ColumnDeclaration::bitmap("provenanceBitmap"),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        // Natural-key uniqueness keeps VectorSimilaritySignal from accumulating
        // duplicate association edges on every 300-second pass.
        // NULL != NULL in SQLite unique indexes, so wing/room-level associations
        // (NULL drawer IDs) do not conflict — acceptable because the signal always
        // produces drawer-level pairs with non-null IDs.
        unique_constraints: vec![vec![
            "sourceWing".to_string(),
            "sourceRoom".to_string(),
            "sourceDrawerId".to_string(),
            "targetWing".to_string(),
            "targetRoom".to_string(),
            "targetDrawerId".to_string(),
            "label".to_string(),
        ]],
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
