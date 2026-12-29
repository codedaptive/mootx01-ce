use super::*;

// ---------------------------------------------------------------------------
// source_catalog
// ---------------------------------------------------------------------------

/// SourceCatalogEntry persistence per arch spec §7.8.2. The durable,
/// queryable record of an external source from which references are
/// learned — the `source` slot of the grounding-driven `learn` verb. The
/// learn verb derives every `LearnedReference`'s genuine lattice anchor
/// from the matching catalog entry (never a sentinel), so the anchor lives
/// here as the same four columns every anchored noun uses (udcCode TEXT NOT
/// NULL DEFAULT '' + udcFacets + wikidataQID + wikidataQidsSecondary;
/// `add_source_catalog_entry` rejects an empty anchor). `kind` is the
/// `SourceKind` raw (Int). `handle` is the source's own canonical locator,
/// indexed for the learn verb's source-resolution probe.
pub(super) fn source_catalog_table() -> TableDeclaration {
    TableDeclaration {
        name: "source_catalog".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::int("kind"),
            ColumnDeclaration::text("handle"),
            ColumnDeclaration::text("addedBy"),
            ColumnDeclaration::timestamp("firstSeen"),
            ColumnDeclaration::new("udcCode", ColumnType::Text)
                .with_default(TypedValue::Text(String::new())),
            ColumnDeclaration::text("udcFacets").nullable(),
            ColumnDeclaration::text("wikidataQID").nullable(),
            ColumnDeclaration::text("wikidataQidsSecondary").nullable(),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
