use super::*;

// ---------------------------------------------------------------------------
// proposals
// ---------------------------------------------------------------------------

/// Proposal persistence per cookbook §2.4.
/// Three Int64 bitmap columns mirror the in-memory value type's
/// adjective / operational / provenance axes; `candidateState` is a
/// fourth bitmap carrying the proposed adjective set the proposal would
/// apply to its target if accepted (cookbook §10.7 candidate_state).
/// The lattice anchor (cookbook §2.7 / I-16) is stored as the same four
/// columns drawers use — udcCode + udcFacets + wikidataQID +
/// wikidataQidsSecondary — with udcCode TEXT NOT NULL DEFAULT '';
/// `add_proposal` rejects an empty anchor before insert. Same headroom
/// convention as kg_facts.
pub(super) fn proposals_table() -> TableDeclaration {
    TableDeclaration {
        name: "proposals".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("targetRowID"),
            ColumnDeclaration::text("justification").nullable(),
            ColumnDeclaration::bitmap("candidateState"),
            ColumnDeclaration::bitmap("adjectiveBitmap"),
            ColumnDeclaration::bitmap("operationalBitmap"),
            ColumnDeclaration::bitmap("provenanceBitmap"),
            ColumnDeclaration::new("udcCode", ColumnType::Text)
                .with_default(TypedValue::Text(String::new())),
            ColumnDeclaration::text("udcFacets").nullable(),
            ColumnDeclaration::text("wikidataQID").nullable(),
            ColumnDeclaration::text("wikidataQidsSecondary").nullable(),
            ColumnDeclaration::timestamp("filedAt"),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: vec![
            // (adjectiveBitmap & 0x3F), the state cluster. Proposals are
            // filtered by lifecycle state — pending while awaiting
            // confirmation vs accepted/rejected/withdrawn afterward — via
            // the per-cluster predicate `(state >> 4) & 0x3`; the field
            // extract is indexed here as on drawers and kg_facts. 6-bit
            // mask (0x3F) to match the full state field.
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
