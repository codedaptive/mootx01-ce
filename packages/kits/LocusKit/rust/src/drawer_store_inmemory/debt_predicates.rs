//! Debt-work predicates (span index, fact vectors, retired holders, fact extraction).
use super::*;

// ---------------------------------------------------------------------------
// Debt-work predicates
// ---------------------------------------------------------------------------

/// Active, non-empty, bit 27 clear — the span-encode duty's work predicate.
/// Also the predicate of the partial indices `idx_drawers_span_debt_bytes` and
/// `idx_drawers_span_debt_count` (`schema/indices.rs`): SQLite uses a partial index only
/// for a query whose WHERE carries the index's own terms, so all read this one
/// function.
pub(crate) fn span_index_debt_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
        StoragePredicate::Neq(
            Column::new(T_DRAWERS, "content"),
            TypedValue::Text(String::new()),
        ),
        StoragePredicate::BitmaskNone {
            column: Column::new(T_DRAWERS, "operationalBitmap"),
            mask: DrawerFeatureFlags::SPAN_INDEXED,
        },
    ])
}

/// Kg-fact bit 14 clear, raw below the Cluster-B floor (16) — the index form
/// of the fact-vector debt. Also the predicate of the partial indices
/// `idx_kg_facts_vector_debt_bytes` and `idx_kg_facts_vector_debt_count`, for the
/// reason `span_index_debt_predicate` gives. The index WHERE text is pinned
/// by existing databases and the fixture signature, so it stays this form;
/// the debt reads add the declared Cluster-A membership on top
/// (`fact_vector_debt_query`), which excludes the undeclared raws 4-15.
pub(crate) fn fact_vector_debt_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Lt(
            Column::new(T_KG_FACTS, "g_state_cluster"),
            TypedValue::Int(RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW as i64),
        ),
        StoragePredicate::BitmaskNone {
            column: Column::new(T_KG_FACTS, "operationalBitmap"),
            mask: KGFact::FACT_VECTORS_INDEXED_FLAG,
        },
    ])
}

/// The fact-vector debt the reads serve: the index form
/// (`fact_vector_debt_predicate`) and the declared Cluster-A membership. The
/// index's own terms stay in the WHERE, because SQLite uses a partial index
/// only when the WHERE carries them, so an undeclared raw 4-15 owes nothing.
pub(crate) fn fact_vector_debt_query() -> StoragePredicate {
    StoragePredicate::And(vec![
        fact_vector_debt_predicate(),
        declared_state_raws::membership(
            Column::new(T_KG_FACTS, "g_state_cluster"),
            declared_state_raws::CURRENTLY_BELIEVED,
        ),
    ])
}

/// Raw at or above the Cluster-B floor (16), kg-fact bit 14 set: the indexed
/// half of the retired fact-vector holders. Also the predicate of the partial
/// index `idx_kg_facts_vector_holders_bytes` (`schema/indices.rs`), so both read this one
/// function. Undeclared raws 4-15 are retired too and are read separately,
/// by `retired_fact_vector_holders`.
pub(crate) fn retired_fact_vector_holder_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Gte(
            Column::new(T_KG_FACTS, "g_state_cluster"),
            TypedValue::Int(RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW as i64),
        ),
        StoragePredicate::BitmaskAll {
            column: Column::new(T_KG_FACTS, "operationalBitmap"),
            mask: KGFact::FACT_VECTORS_INDEXED_FLAG,
        },
    ])
}

/// A fact-extraction source (live, active cluster or superseded), non-empty,
/// bit 28 clear — the distilled-fact extraction duty's work predicate. A
/// successful zero-fact extraction sets the bit too, so absence of KGFact rows
/// is never interpreted as unfinished work.
pub(super) fn fact_extraction_debt_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        fact_extraction_source_predicate(),
        StoragePredicate::Neq(
            Column::new(T_DRAWERS, "content"),
            TypedValue::Text(String::new()),
        ),
        StoragePredicate::BitmaskNone {
            column: Column::new(T_DRAWERS, "operationalBitmap"),
            mask: DrawerFeatureFlags::FACTS_EXTRACTED,
        },
    ])
}
