use super::*;

// ---------------------------------------------------------------------------
// kg_facts
// ---------------------------------------------------------------------------

/// KGFact persistence per spec section 4.1. Three Int64 bitmap columns
/// mirror the in-memory value type's adjective / operational /
/// provenance axes, same headroom convention as drawers.
pub(super) fn kg_facts_table() -> TableDeclaration {
    TableDeclaration {
        name: "kg_facts".to_string(),
        columns: vec![
            ColumnDeclaration::text("derivation_result_id").nullable(),
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("subject"),
            ColumnDeclaration::text("predicate"),
            ColumnDeclaration::text("object"),
            ColumnDeclaration::text("sourceDrawerID"),
            // Provenance columns that are deliberately NOT sourceDrawerID:
            // the filing host identity, and the foreign palace's own key and
            // record id for imported facts. sourceDrawerID carries a local
            // drawer id or "" and nothing else. All three default to "" so a
            // locally-filed, unanchored fact writes empty strings in each.
            // The palace re-import dedup signature reads foreignSourceKey.
            ColumnDeclaration::text("addedBy"),
            ColumnDeclaration::text("foreignSourceKey"),
            ColumnDeclaration::text("foreignRecordID"),
            ColumnDeclaration::text("evidenceQuote"),
            ColumnDeclaration::int("evidenceStart").with_default(TypedValue::Int(-1)),
            ColumnDeclaration::int("evidenceEnd").with_default(TypedValue::Int(-1)),
            ColumnDeclaration::int("evidenceStartUTF8Byte").with_default(TypedValue::Int(-1)),
            ColumnDeclaration::int("evidenceEndUTF8Byte").with_default(TypedValue::Int(-1)),
            ColumnDeclaration::text("sourceDigest"),
            ColumnDeclaration::text("extractorProviderID"),
            ColumnDeclaration::text("extractorModelID"),
            ColumnDeclaration::text("extractorModelVersion"),
            ColumnDeclaration::text("extractionSchemaVersion"),
            ColumnDeclaration::text("searchProjection"),
            ColumnDeclaration::text("searchProjectionVersion"),
            ColumnDeclaration::bitmap("adjectiveBitmap"),
            ColumnDeclaration::bitmap("operationalBitmap"),
            ColumnDeclaration::bitmap("provenanceBitmap"),
            // v22 (ADR-037): the templates that produced the fact, one
            // permanent bit per template (0–62), 0 = none recorded. The
            // template-to-bit table lives in the template library.
            ColumnDeclaration::bitmap("template_bitmap"),
            ColumnDeclaration::timestamp("filedAt"),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: vec![
            // (adjectiveBitmap & 0x3F), the raw 6-bit RowState. Active
            // kgFact recall filters to the declared Cluster-A raws 0-3
            // (active/pending/contested/accepted), read through
            // `declared_state_raws::membership`; every retired raw, declared
            // or undeclared, is excluded. The state extract is indexed here
            // as on drawers. 6-bit mask (0x3F) to match the full state field,
            // as on drawers.
            GeneratedColumn::new(
                "g_state_cluster",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("adjectiveBitmap".to_string())),
                    Box::new(GeneratedExpression::Literal(0x3F)),
                ),
            ),
        ],
        append_only: false,
        hashable: false,
    }
}
