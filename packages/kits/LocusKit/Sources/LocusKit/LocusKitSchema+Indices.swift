// LocusKitSchema+Indices.swift: one data table (the declared index list), data not code; stays whole under the small-files conversion.

import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - indices

    /// Every declared index. The bit-range functional indices name generated columns,
    /// not inline "column & mask" SQL expressions.
    static let indices: [IndexDeclaration] = [
        // drawers: the container index on parent_node_id
        IndexDeclaration(name: "idx_drawers_parent_node_id", table: "drawers", columns: ["parent_node_id"]),
        IndexDeclaration(name: "idx_drawers_sourceFile", table: "drawers", columns: ["sourceFile"]),
        IndexDeclaration(name: "idx_drawers_tombstoned", table: "drawers", columns: ["tombstonedAt"]),
        IndexDeclaration(name: "idx_drawers_lineageID", table: "drawers", columns: ["lineageID"]),
        IndexDeclaration(name: "idx_drawers_udcCode", table: "drawers", columns: ["udcCode"]),
        // filedAt — the drawer reads ordered by filedAt ascending: the
        // training-corpus ID read (`activeCorpusContentIDs`, filedAt then
        // content then id, LIMIT the retraining budget) and the consolidation
        // candidate scan (`drawersEligibleForConsolidation`). With the index
        // SQLite walks it in order instead of sorting every matching row. The
        // recall scan orders by eventTime and uses idx_drawers_eventTime.
        IndexDeclaration(name: "idx_drawers_filedAt", table: "drawers", columns: ["filedAt"]),
        // v23: every ordering and window reads event time.
        IndexDeclaration(name: "idx_drawers_eventTime", table: "drawers", columns: ["eventTime"]),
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
        // in row order rather than in random id order (about 1 µs a row in
        // id order, under 0.1 µs in row order). Index-only addition: the
        // schema version is unchanged and every open, `mootx01 upgrade`
        // included, creates declared indices IF NOT EXISTS.
        //
        // The id-paging indices here and on kg_facts are declared in byte
        // order. On PostgreSQL PersistenceKit compares and orders Text by
        // UTF-8 bytes (COLLATE "C"), so only a byte-order index serves an
        // `id > cursor ORDER BY id` page; SQLite (whose BINARY collation is
        // byte order already) and the InMemory store ignore collation. Each carries a `_bytes`
        // name because CREATE INDEX IF NOT EXISTS keeps an existing index
        // of the same name, so collating an index needs a new name. On an
        // upgraded estate the v23 → v24 hop drops the old uncollated index.
        IndexDeclaration(name: "idx_drawers_span_debt_bytes", table: "drawers",
                         columns: ["tombstonedAt", "id"],
                         predicate: DrawerStore.spanIndexDebtPredicate,
                         collation: .byteOrder),
        IndexDeclaration(name: "idx_drawers_span_debt_count", table: "drawers",
                         columns: ["tombstonedAt", "operationalBitmap"],
                         predicate: DrawerStore.spanIndexDebtPredicate),
        // Active drawers by id, in byte order: on PostgreSQL it serves the
        // id-paged reads `activeDrawersAfter`, `activeDrawersAfterStrict`
        // and `factExtractionDebtBatch`. On SQLite without ANALYZE the
        // planner keeps idx_drawers_tombstoned for those reads.
        IndexDeclaration(name: "idx_drawers_active_id_bytes", table: "drawers",
                         columns: ["id"],
                         predicate: .isNull(Column(table: "drawers", name: "tombstonedAt")),
                         collation: .byteOrder),
        // bit-range functional indices, now on generated columns
        IndexDeclaration(name: "idx_drawers_provenance_source", table: "drawers", columns: ["g_provenance_source"]),
        IndexDeclaration(name: "idx_drawers_provenance_confirmation", table: "drawers", columns: ["g_provenance_confirmation"]),
        IndexDeclaration(name: "idx_drawers_operational_channel", table: "drawers", columns: ["g_operational_channel"]),
        IndexDeclaration(name: "idx_drawers_state_cluster", table: "drawers", columns: ["g_state_cluster"]),
        // tunnels
        IndexDeclaration(name: "idx_tunnels_source", table: "tunnels", columns: ["sourceWing", "sourceRoom"]),
        IndexDeclaration(name: "idx_tunnels_target", table: "tunnels", columns: ["targetWing", "targetRoom"]),
        // Parent-edge lookup: find the parent tunnel for a child drawer,
        // and find all children of a parent drawer.
        IndexDeclaration(name: "idx_tunnels_kind_source_drawer", table: "tunnels", columns: ["kind_id", "sourceDrawerId"]),
        IndexDeclaration(name: "idx_tunnels_kind_target_drawer", table: "tunnels", columns: ["kind_id", "targetDrawerId"]),
        // diary
        IndexDeclaration(name: "idx_diary_agent", table: "diary", columns: ["agentName"]),
        IndexDeclaration(name: "idx_diary_wing", table: "diary", columns: ["wing"]),
        IndexDeclaration(name: "idx_diary_filedAt", table: "diary", columns: ["filedAt"]),
        // kg_facts
        IndexDeclaration(name: "idx_kg_facts_sourceDrawer", table: "kg_facts", columns: ["sourceDrawerID"]),
        IndexDeclaration(name: "idx_kg_facts_subject", table: "kg_facts", columns: ["subject"]),
        IndexDeclaration(name: "idx_kg_facts_state_cluster", table: "kg_facts", columns: ["g_state_cluster"]),
        // Retired facts at raw 16 and above still holding span vectors (Cluster
        // B/C, bit 14 set; undeclared raws 4-15 are read by the plain
        // idx_kg_facts_state_cluster index, see `retiredFactVectorHolders`):
        // the span-encode duty's sweep pages them by id every batch and its
        // debt count counts them every tick. Without this index SQLite answers
        // `ORDER BY id LIMIT n` by walking the whole primary key and testing
        // every row's bitmap, a full kg_facts scan per batch when holders are
        // few, which is the steady state. The partial index holds only the
        // holders, so both reads cost the number of holders. Keyed on
        // (g_state_cluster, id) so the planner prefers it over
        // idx_kg_facts_state_cluster for the count too. Index-only addition:
        // the schema version is unchanged and every open, `mootx01 upgrade`
        // included, creates declared indices IF NOT EXISTS. Byte order and
        // the `_bytes` name: see idx_drawers_span_debt_bytes.
        IndexDeclaration(name: "idx_kg_facts_vector_holders_bytes", table: "kg_facts",
                         columns: ["g_state_cluster", "id"],
                         predicate: DrawerStore.retiredFactVectorHolderPredicate,
                         collation: .byteOrder),
        // Facts owed their two span vectors. Both indices cover raws 0-15 with
        // bit 14 clear (the `< 16` WHERE); the debt batch and the debt count
        // AND the declared Cluster A membership (raws 0-3) onto that, so the
        // undeclared raws 4-15 the index also holds are never read as debt.
        // The fact batch pages the debt by id and the debt count counts it
        // every tick. Without these the page walked the whole primary key when the
        // debt was empty (about 1.2 s at 1M facts, the steady state) and the
        // count read every active fact. The page index is keyed on id so a
        // large debt is never sorted; the count index (g_state_cluster,
        // operationalBitmap) covers both predicate columns, so the count reads
        // no table row, and its leading range column is what makes the
        // planner choose it over idx_kg_facts_state_cluster. Index-only, as
        // above. The page index is in byte order under a `_bytes` name: see
        // idx_drawers_span_debt_bytes.
        IndexDeclaration(name: "idx_kg_facts_vector_debt_bytes", table: "kg_facts",
                         columns: ["id"],
                         predicate: DrawerStore.factVectorDebtPredicate,
                         collation: .byteOrder),
        IndexDeclaration(name: "idx_kg_facts_vector_debt_count", table: "kg_facts",
                         columns: ["g_state_cluster", "operationalBitmap"],
                         predicate: DrawerStore.factVectorDebtPredicate),
        // proposals — query paths: by target row (which proposals act
        // on a row), by lattice anchor (anchor resolution), and by
        // lifecycle state cluster (pending vs resolved)
        IndexDeclaration(name: "idx_proposals_target", table: "proposals", columns: ["targetRowID"]),
        IndexDeclaration(name: "idx_proposals_udcCode", table: "proposals", columns: ["udcCode"]),
        IndexDeclaration(name: "idx_proposals_state_cluster", table: "proposals", columns: ["g_state_cluster"]),
        // associations — edge-lookup query paths mirror tunnels (source +
        // target endpoint), plus the lattice-anchor resolution index.
        IndexDeclaration(name: "idx_associations_source", table: "associations", columns: ["sourceWing", "sourceRoom"]),
        IndexDeclaration(name: "idx_associations_target", table: "associations", columns: ["targetWing", "targetRoom"]),
        IndexDeclaration(name: "idx_associations_udcCode", table: "associations", columns: ["udcCode"]),
        // learned_references — query paths: by handle (does this reference
        // already exist?), by source (refresh sweep over one source's
        // references), and by lattice anchor (anchor resolution).
        IndexDeclaration(name: "idx_learned_references_handle", table: "learned_references", columns: ["handle"]),
        IndexDeclaration(name: "idx_learned_references_source", table: "learned_references", columns: ["sourceCatalogID"]),
        IndexDeclaration(name: "idx_learned_references_udcCode", table: "learned_references", columns: ["udcCode"]),
        // source_catalog — query path: by handle (does this source already
        // have a catalog entry? — the learn verb's source-resolution probe).
        IndexDeclaration(name: "idx_source_catalog_handle", table: "source_catalog", columns: ["handle"]),
        // recall_trace — query paths: by target (reward lookup) and by
        // recalledAt (chronological reward sweep)
        IndexDeclaration(name: "idx_recall_trace_target", table: "recall_trace", columns: ["target"]),
        IndexDeclaration(name: "idx_recall_trace_recalledAt", table: "recall_trace", columns: ["recalledAt"]),
        // nodes — node-tree integrity: parent_id for child queries,
        // (parent_id, lookup_name) supports I-NT-4 active-uniqueness lookup
        // (app-layer enforcement only — partial unique not DB-enforceable),
        // (depth, lookup_name) for depth-scoped resolution.
        IndexDeclaration(name: "idx_nodes_parent_id", table: "nodes", columns: ["parent_id"]),
        IndexDeclaration(name: "idx_nodes_parent_lookup", table: "nodes", columns: ["parent_id", "lookup_name"]),
        IndexDeclaration(name: "idx_nodes_depth_lookup", table: "nodes", columns: ["depth", "lookup_name"]),
    ]
}
