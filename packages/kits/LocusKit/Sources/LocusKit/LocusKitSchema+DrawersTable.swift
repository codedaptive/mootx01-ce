import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - drawers

    /// The drawer table. Primary key `id` is TEXT storing a UUID string.
    /// Current gated write paths (`DrawerStore.requireUuid`) validate that
    /// ids are well-formed UUIDs before any insert; `Drawer`'s initializer
    /// defaults `id` to `UUID().uuidString`.
    ///
    /// Generated columns expose the indexed bit-range field extracts
    /// the retrieval layer dispatches on. They are derived from the
    /// three bitmap columns and indexed (`LocusKitSchema+Indices.swift`) like ordinary columns.
    static let drawersTable = TableDeclaration(
        name: "drawers",
        columns: [
            .text("id"),
            .text("content"),
            // FK to nodes.id: the container node holding this drawer, a room or a chest
            // under one. The wing and room are reached through the node tree.
            .text("parent_node_id"),
            .text("sourceFile", nullable: true),
            .int("chunkIndex", nullable: true),
            .text("addedBy"),
            .timestamp("filedAt"),
            // Two clocks. filedAt is the ingest instant. eventTime is when the content
            // happened or was authored, and it is the only clock any ordering or window
            // reads. NOT NULL since v23: every capture path resolves it (creation time
            // when the caller gives none). The v22 → v23 hop repaired every older row,
            // and no reader substitutes a value.
            .timestamp("eventTime"),
            .text("embeddingModelID"),
            .timestamp("tombstonedAt", nullable: true),
            .text("removedByBatch", nullable: true),
            .bitmap("provenance"),
            .bitmap("adjectiveBitmap"),
            .bitmap("operationalBitmap"),
            // lineageID defaults to the empty string, which
            // intentionally does not parse as a UUID; drawerFromRow
            // decodes that case to the drawer's own row key, so legacy
            // or unset rows never collide on a single lineage and every
            // read decodes the same one.
            ColumnDeclaration(name: "lineageID", type: .text,
                              nullable: false, defaultValue: .text("")),
            ColumnDeclaration(name: "udcCode", type: .text,
                              nullable: false, defaultValue: .text("")),
            .text("udcFacets", nullable: true),
            .text("wikidataQID", nullable: true),
            .text("wikidataQidsSecondary", nullable: true),
            // Extension column for unforeseen per-drawer typed attributes (future axes,
            // experimental fields). Nullable, so an empty value costs almost nothing,
            // and a new attribute needs no migration.
            .json("ext", nullable: true),
            // At-rest encryption key identifier (federation disclosure controls,
            // Appendix A.1). NULL = plaintext row (mode 1). Non-null references
            // keys.key_id and means the content column is ciphertext under that key.
            // Nullable so plaintext estates write nothing here.
            .text("keyID", nullable: true),
            // Per-row content hash, computed by the hash-on-write hook (HashingRowStore).
            // BLOB nullable: NULL on rows the hook has not hashed. The Merkle rollup reads
            // this column to build room, wing and estate roots.
            .blob("content_hash", nullable: true),
            // The row's Fingerprint256 (32-byte little-endian wire
            // format, see Fingerprint256.wireBytes), computed by
            // DrawerStore at every insert and refreshed at every update
            // that can change a fingerprint input (adjectiveBitmap,
            // operationalBitmap, provenance, udcCode, wikidataQID —
            // see EstateFingerprintFamilies.fingerprint(of:)).
            // `fingerprintsCaptured`/`fingerprintBitSeries` read this
            // column directly instead of recomputing per call. Nullable
            // only so a row can never fail a NOT NULL constraint if a
            // future write path is added without going through
            // DrawerStore's refresh helper; DrawerStore always populates
            // it and treats a NULL/malformed value at read time as a
            // fail-loud LocusKitError, not a silent fallback.
            .blob("content_fingerprint", nullable: true),
            // SSC facts (Encoder Rerank Program §6): the grammar-v1 fact
            // anchors of `content` as inner text without the `(*[` `]*)`
            // delimiters, pairs comma-separated (`kind: hobby, entity:
            // painting, place: brazil`). NULL when the content has no fact
            // anchors, and NULL after every content write — the statement
            // that bumps content_hash clears it — which is the enrichment
            // stage's "needs facts" predicate. Written by
            // `Estate.setSSCFacts`; read into the BM25 document
            // (SSCFacts.lexicalSupplement) and the candidate row. A plain
            // `drawers` column, so it rides the sync manifest unchanged.
            .text("ssc_facts", nullable: true),
            // Subject trio: the one-sentence
            // AI-facing summary of this drawer's content. The three columns
            // are NULL together or populated together (one atomic UPDATE via
            // Estate.setSubjectRepresentation); every write that
            // touches `content` NULLs all three in the same statement
            // (regeneration trigger + erasure scrub). NULL `subject` is
            // the backfill-eligibility predicate. The subject is RETURNED
            // on recall rows, never indexed or searched (design ruling:
            // ranking math is content-only), so it is excluded from the
            // content digest/revision that feed the index pipeline.
            // `subject_pipeline_version` carries the producer provenance
            // tier ("ai-v1" filing/backfill AI; "minillm-v1" model rider).
            // No token-count column: the subject is length-contracted
            // (~120 chars) at every producer boundary.
            .text("subject", nullable: true),
            .text("subject_pipeline_version", nullable: true),
            .timestamp("subject_at", nullable: true),
        ],
        primaryKey: ["id"],
        generatedColumns: [
            // (adjectiveBitmap & 0x3F), the state field. Indexed for
            // the active-predecessor lookup in the supersession
            // cascade and for state-filtered reads. Cookbook §2.3
            // 6-bit field; the cluster filters test this indexed value.
            GeneratedColumn(
                name: "g_state_cluster",
                type: .int,
                expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
            ),
            // (provenance & 0xF), the low four bits of the source type (bits 0–5).
            GeneratedColumn(
                name: "g_provenance_source",
                type: .int,
                expression: .bitAnd(.column("provenance"), .literal(0xF))
            ),
            // (provenance >> 4) & 0x7 reads bits 4–6. Confirmation is bits 18–23
            // (Provenance.swift), so this column does not extract it, and no LocusKit
            // Swift code queries it.
            GeneratedColumn(
                name: "g_provenance_confirmation",
                type: .int,
                expression: .bitAnd(.shiftRight(.column("provenance"), 4), .literal(0x7))
            ),
            // (operationalBitmap & 0xF), the low four bits of the capture channel (bits 0–5).
            GeneratedColumn(
                name: "g_operational_channel",
                type: .int,
                expression: .bitAnd(.column("operationalBitmap"), .literal(0xF))
            )
        ],
        hashable: true
    )
}
