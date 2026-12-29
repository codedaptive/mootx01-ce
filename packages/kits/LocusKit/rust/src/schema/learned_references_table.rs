use super::*;

// ---------------------------------------------------------------------------
// learned_references
// ---------------------------------------------------------------------------

/// LearnedReference persistence per arch spec §7.8.2,
/// and cookbook §2.4/§2.7. The substrate the grounding-driven `learn` verb
/// writes to (learnedReference is the only noun accepting learn). Mirrors
/// `associations` structurally — a required lattice anchor stored as the
/// same four columns (udcCode TEXT NOT NULL DEFAULT '' + udcFacets +
/// wikidataQID + wikidataQidsSecondary; `add_learned_reference` rejects an
/// empty anchor), three Int64 bitmap columns, and the soft-delete
/// reservation. Two content columns replace the edge endpoints:
/// `sourceCatalogID` (the SourceCatalogEntry reference, stored as an
/// identifier the way kg_facts stores sourceDrawerID) and `handle` (the
/// reference URI). No generated columns — the query paths are id, handle,
/// source, and the lattice anchor. The refresh_policy / drift_severity /
/// mode / source operational axes (cookbook §2.4) live in
/// operationalBitmap, not as columns.
pub(super) fn learned_references_table() -> TableDeclaration {
    TableDeclaration {
        name: "learned_references".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("sourceCatalogID"),
            ColumnDeclaration::text("handle"),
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
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
