use super::*;

// ---------------------------------------------------------------------------
// diary
// ---------------------------------------------------------------------------

/// operationalBitmap default 0 = eventClass .capture, severity .trace,
/// actorClass .user, batch .standalone, requiresFollowup false. Same
/// headroom convention as drawers.
///
/// `reward` (REAL nullable): explicit quality signal populated at write
/// time by callers that have a score (user rating, model confidence,
/// etc.). `None` = no explicit reward; daemon falls back to
/// `RecallTraceItem.used`. See NEURONKIT_SPEC § 9 C-15.
///
/// `rewardProvenance` (TEXT nullable): human-readable tag for how
/// `reward` was derived. `None` when `reward` is `None`.
pub(super) fn diary_table() -> TableDeclaration {
    TableDeclaration {
        name: "diary".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("agentName"),
            ColumnDeclaration::text("entry"),
            ColumnDeclaration::text("topic"),
            ColumnDeclaration::text("wing"),
            ColumnDeclaration::text("room"),
            ColumnDeclaration::timestamp("filedAt"),
            ColumnDeclaration::text("embeddingModelID"),
            ColumnDeclaration::timestamp("tombstonedAt").nullable(),
            ColumnDeclaration::text("removedByBatch").nullable(),
            ColumnDeclaration::bitmap("operationalBitmap"),
            // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
            ColumnDeclaration::float("reward").nullable(),
            // Provenance tag for the reward value.
            ColumnDeclaration::text("rewardProvenance").nullable(),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
