// One function of 289 lines; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

// ---------------------------------------------------------------------------
// indices
// ---------------------------------------------------------------------------

/// Every index in the schema, including the bit-range functional indices.
/// Those name generated columns rather than inline "column & mask" SQL
/// expressions.
pub(super) fn indices() -> Vec<IndexDeclaration> {
    vec![
        // drawers — parent_node_id index (node-tree integrity NT-L2)
        IndexDeclaration::new(
            "idx_drawers_parent_node_id",
            "drawers",
            vec!["parent_node_id".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_sourceFile",
            "drawers",
            vec!["sourceFile".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_tombstoned",
            "drawers",
            vec!["tombstonedAt".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_lineageID",
            "drawers",
            vec!["lineageID".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_udcCode",
            "drawers",
            vec!["udcCode".to_string()],
        ),
        // filedAt — the drawer reads ordered by filedAt ascending: the
        // training-corpus ID read (`active_corpus_content_ids_limited`, filedAt
        // then content then id, LIMIT the retraining budget) and the
        // consolidation candidate scan (`drawers_eligible_for_consolidation`).
        // With the index SQLite walks it in order instead of sorting every
        // matching row. The recall scan orders by eventTime and uses
        // idx_drawers_eventTime.
        IndexDeclaration::new(
            "idx_drawers_filedAt",
            "drawers",
            vec!["filedAt".to_string()],
        ),
        // v23: every ordering and window reads event time.
        IndexDeclaration::new(
            "idx_drawers_eventTime",
            "drawers",
            vec!["eventTime".to_string()],
        ),
        // The span-encode duty's drawer debt (active, non-empty, bit 27 clear):
        // its batch pages it by id and its debt count counts it every tick.
        // Without these SQLite read every live drawer for both (the batch
        // through idx_drawers_tombstoned plus a sort, about 90 ms per call at
        // 1M drawers whatever the debt). Two partial indices hold only owed
        // drawers. The page index is keyed (tombstonedAt, id): the predicate's
        // `tombstonedAt IS NULL` is an equality on its first column, so the
        // page walks id order from the cursor and stops at the limit. The
        // count index is keyed (tombstonedAt, operationalBitmap), with no id,
        // so a count that must re-check `content` per entry visits table rows
        // in row order rather than in random id order. Indices need no schema
        // version bump: every open, `mootx01 upgrade` included, creates declared
        // indices IF NOT EXISTS. Must stay identical to the other port's declaration.
        //
        // The id-paging indices here and on kg_facts are declared in byte
        // order. On PostgreSQL PersistenceKit compares and orders Text by
        // UTF-8 bytes (COLLATE "C"), so only a byte-order index serves an
        // `id > cursor ORDER BY id` page; SQLite (whose BINARY collation is
        // byte order already) and the InMemory store ignore collation. Each carries a `_bytes` name
        // because CREATE INDEX IF NOT EXISTS keeps an existing index of the
        // same name, so collating an index needs a new name. The v23 → v24
        // hop drops the old uncollated index on an upgraded estate.
        IndexDeclaration::new(
            "idx_drawers_span_debt_bytes",
            "drawers",
            vec!["tombstonedAt".to_string(), "id".to_string()],
        )
        .with_predicate(crate::drawer_store_inmemory::span_index_debt_predicate())
        .with_collation(IndexCollation::ByteOrder),
        IndexDeclaration::new(
            "idx_drawers_span_debt_count",
            "drawers",
            vec!["tombstonedAt".to_string(), "operationalBitmap".to_string()],
        )
        .with_predicate(crate::drawer_store_inmemory::span_index_debt_predicate()),
        // Active drawers by id, in byte order: on PostgreSQL it serves the
        // id-paged reads `active_drawers_after` and `fact_extraction_debt_batch`.
        // On SQLite without ANALYZE the planner keeps idx_drawers_tombstoned
        // for those reads. Must stay identical to the other port's declaration.
        IndexDeclaration::new("idx_drawers_active_id_bytes", "drawers", vec!["id".to_string()])
            .with_predicate(StoragePredicate::IsNull(Column::new("drawers", "tombstonedAt")))
            .with_collation(IndexCollation::ByteOrder),
        // bit-range functional indices, on generated columns
        IndexDeclaration::new(
            "idx_drawers_provenance_source",
            "drawers",
            vec!["g_provenance_source".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_provenance_confirmation",
            "drawers",
            vec!["g_provenance_confirmation".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_operational_channel",
            "drawers",
            vec!["g_operational_channel".to_string()],
        ),
        IndexDeclaration::new(
            "idx_drawers_state_cluster",
            "drawers",
            vec!["g_state_cluster".to_string()],
        ),
        // tunnels
        IndexDeclaration::new(
            "idx_tunnels_source",
            "tunnels",
            vec!["sourceWing".to_string(), "sourceRoom".to_string()],
        ),
        IndexDeclaration::new(
            "idx_tunnels_target",
            "tunnels",
            vec!["targetWing".to_string(), "targetRoom".to_string()],
        ),
        // Parent-edge lookup: find the parent tunnel for a child drawer,
        // and find all children of a parent drawer (node-tree integrity, NT-L5).
        IndexDeclaration::new(
            "idx_tunnels_kind_source_drawer",
            "tunnels",
            vec!["kind_id".to_string(), "sourceDrawerId".to_string()],
        ),
        IndexDeclaration::new(
            "idx_tunnels_kind_target_drawer",
            "tunnels",
            vec!["kind_id".to_string(), "targetDrawerId".to_string()],
        ),
        // diary
        IndexDeclaration::new("idx_diary_agent", "diary", vec!["agentName".to_string()]),
        IndexDeclaration::new("idx_diary_wing", "diary", vec!["wing".to_string()]),
        IndexDeclaration::new("idx_diary_filedAt", "diary", vec!["filedAt".to_string()]),
        // kg_facts
        IndexDeclaration::new(
            "idx_kg_facts_sourceDrawer",
            "kg_facts",
            vec!["sourceDrawerID".to_string()],
        ),
        IndexDeclaration::new(
            "idx_kg_facts_subject",
            "kg_facts",
            vec!["subject".to_string()],
        ),
        IndexDeclaration::new(
            "idx_kg_facts_state_cluster",
            "kg_facts",
            vec!["g_state_cluster".to_string()],
        ),
        // Retired facts at raw 16 and above still holding span vectors (Cluster
        // B/C, bit 14 set; undeclared raws 4-15 are read by a plain index, see
        // `retired_fact_vector_holders`): the span-encode duty's sweep pages them
        // by id every batch and its
        // debt count counts them every tick. Without this index SQLite answers
        // `ORDER BY id LIMIT n` by walking the whole primary key and testing
        // every row's bitmap, a full kg_facts scan per batch when holders are
        // few, which is the steady state. The partial index holds only the
        // holders, so both reads cost the number of holders. Keyed on
        // (g_state_cluster, id) so the planner prefers it over
        // idx_kg_facts_state_cluster for the count too. Indices need no schema
        // version bump: every open, `mootx01 upgrade` included, creates declared
        // indices IF NOT EXISTS. Byte order and the `_bytes` name: see
        // idx_drawers_span_debt_bytes. Must stay identical to the other port's
        // declaration.
        IndexDeclaration::new(
            "idx_kg_facts_vector_holders_bytes",
            "kg_facts",
            vec!["g_state_cluster".to_string(), "id".to_string()],
        )
        .with_predicate(crate::drawer_store_inmemory::retired_fact_vector_holder_predicate())
        .with_collation(IndexCollation::ByteOrder),
        // Facts owed their two span vectors. Both indices cover raws 0-15 with
        // bit 14 clear (the `< 16` WHERE); the debt batch and the debt count
        // AND the declared Cluster A membership (raws 0-3) onto that, so the
        // undeclared raws 4-15 the index also holds are never read as debt.
        // The fact batch pages the debt by id and the debt count counts it
        // every tick. Without these the page walked the whole primary key when the
        // debt was empty (the steady state) and the count read every active
        // fact. The page index is keyed on id so a large debt is never sorted;
        // the count index (g_state_cluster, operationalBitmap) covers both
        // predicate columns, so the count reads no table row, and its leading
        // range column is what makes the planner choose it over
        // idx_kg_facts_state_cluster. Needs no schema version bump, as above.
        // The page index is in byte order under a `_bytes` name: see
        // idx_drawers_span_debt_bytes.
        IndexDeclaration::new("idx_kg_facts_vector_debt_bytes", "kg_facts", vec!["id".to_string()])
            .with_predicate(crate::drawer_store_inmemory::fact_vector_debt_predicate())
            .with_collation(IndexCollation::ByteOrder),
        IndexDeclaration::new(
            "idx_kg_facts_vector_debt_count",
            "kg_facts",
            vec!["g_state_cluster".to_string(), "operationalBitmap".to_string()],
        )
        .with_predicate(crate::drawer_store_inmemory::fact_vector_debt_predicate()),
        // proposals — query paths: by target row, by lattice anchor
        // (anchor resolution), and by lifecycle state cluster
        IndexDeclaration::new(
            "idx_proposals_target",
            "proposals",
            vec!["targetRowID".to_string()],
        ),
        IndexDeclaration::new(
            "idx_proposals_udcCode",
            "proposals",
            vec!["udcCode".to_string()],
        ),
        IndexDeclaration::new(
            "idx_proposals_state_cluster",
            "proposals",
            vec!["g_state_cluster".to_string()],
        ),
        // associations — edge-lookup query paths mirror tunnels (source +
        // target endpoint), plus the lattice-anchor resolution index.
        IndexDeclaration::new(
            "idx_associations_source",
            "associations",
            vec!["sourceWing".to_string(), "sourceRoom".to_string()],
        ),
        IndexDeclaration::new(
            "idx_associations_target",
            "associations",
            vec!["targetWing".to_string(), "targetRoom".to_string()],
        ),
        IndexDeclaration::new(
            "idx_associations_udcCode",
            "associations",
            vec!["udcCode".to_string()],
        ),
        // learned_references — query paths: by handle (does this reference
        // already exist?), by source (refresh sweep over one source's
        // references), and by lattice anchor (anchor resolution).
        IndexDeclaration::new(
            "idx_learned_references_handle",
            "learned_references",
            vec!["handle".to_string()],
        ),
        IndexDeclaration::new(
            "idx_learned_references_source",
            "learned_references",
            vec!["sourceCatalogID".to_string()],
        ),
        IndexDeclaration::new(
            "idx_learned_references_udcCode",
            "learned_references",
            vec!["udcCode".to_string()],
        ),
        // source_catalog — query path: by handle (does this source already
        // have a catalog entry? — the learn verb's source-resolution probe).
        IndexDeclaration::new(
            "idx_source_catalog_handle",
            "source_catalog",
            vec!["handle".to_string()],
        ),
        // recall_trace — query paths: by target (reward lookup) and by
        // recalledAt (chronological reward sweep)
        IndexDeclaration::new(
            "idx_recall_trace_target",
            "recall_trace",
            vec!["target".to_string()],
        ),
        IndexDeclaration::new(
            "idx_recall_trace_recalledAt",
            "recall_trace",
            vec!["recalledAt".to_string()],
        ),
        // nodes — node-tree integrity: parent_id for child queries,
        // (parent_id, lookup_name) supports I-NT-4 active-uniqueness lookup
        // (app-layer enforcement only — partial unique not DB-enforceable),
        // (depth, lookup_name) for depth-scoped resolution.
        IndexDeclaration::new(
            "idx_nodes_parent_id",
            "nodes",
            vec!["parent_id".to_string()],
        ),
        IndexDeclaration::new(
            "idx_nodes_parent_lookup",
            "nodes",
            vec!["parent_id".to_string(), "lookup_name".to_string()],
        ),
        IndexDeclaration::new(
            "idx_nodes_depth_lookup",
            "nodes",
            vec!["depth".to_string(), "lookup_name".to_string()],
        ),
    ]
}
