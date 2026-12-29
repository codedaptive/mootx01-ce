// One function of 147 lines plus its doc comment; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

// ---------------------------------------------------------------------------
// drawers
// ---------------------------------------------------------------------------

/// The drawer table. Primary key `id` is TEXT, not UUID: LocusKit
/// drawer ids are arbitrary content strings ("d1",
/// "supersedes:<a>:<b>"), never UUIDs, so the key is a plain text
/// column and the store does not rely on UUID key resolution.
///
/// Generated columns expose the indexed bit-range field extracts the
/// retrieval layer dispatches on. They are derived from the three
/// bitmap columns and indexed below like ordinary columns.
pub(super) fn drawers_table() -> TableDeclaration {
    TableDeclaration {
        name: "drawers".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("content"),
            // FK to nodes.id: the room or chest that holds this drawer (node-tree
            // integrity NT-L2). Chests sit below rooms (ADR-026).
            ColumnDeclaration::text("parent_node_id"),
            ColumnDeclaration::text("sourceFile").nullable(),
            ColumnDeclaration::int("chunkIndex").nullable(),
            ColumnDeclaration::text("addedBy"),
            ColumnDeclaration::timestamp("filedAt"),
            // The only clock any ordering or window reads. NOT NULL since v23:
            // every capture path resolves it, the v22 → v23 hop repairs rows that
            // have none, and the reader substitutes nothing.
            ColumnDeclaration::timestamp("eventTime"),
            ColumnDeclaration::text("embeddingModelID"),
            ColumnDeclaration::timestamp("tombstonedAt").nullable(),
            ColumnDeclaration::text("removedByBatch").nullable(),
            ColumnDeclaration::bitmap("provenance"),
            ColumnDeclaration::bitmap("adjectiveBitmap"),
            ColumnDeclaration::bitmap("operationalBitmap"),
            // lineageID defaults to the empty string, which intentionally
            // does not parse as a UUID; `drawer_from_row` decodes that case
            // to the drawer's own row key, so legacy or unset rows never
            // collide on a single lineage and every read decodes the same
            // one.
            ColumnDeclaration::new("lineageID", ColumnType::Text)
                .with_default(TypedValue::Text(String::new())),
            ColumnDeclaration::new("udcCode", ColumnType::Text)
                .with_default(TypedValue::Text(String::new())),
            ColumnDeclaration::text("udcFacets").nullable(),
            ColumnDeclaration::text("wikidataQID").nullable(),
            ColumnDeclaration::text("wikidataQidsSecondary").nullable(),
            // Reserve-space: single typed-flexible extension column,
            // present, nullable, empty cost approaching zero.
            // Absorbs unforeseeable per-drawer typed attributes (future
            // axes, experimental fields) with no migration.
            ColumnDeclaration::json("ext").nullable(),
            // At-rest encryption key identifier (federation disclosure controls
            // Appendix A.1). NULL = plaintext row. Nullable so plaintext estates
            // write nothing here.
            ColumnDeclaration::text("keyID").nullable(),
            // Per-row content hash computed by the hash-on-write hook
            // (NT-P2 HashingRowStore). BLOB nullable: NULL on rows that predate
            // hash-on-write. The Merkle rollup (NT-L3) reads this column to build
            // room/wing/estate roots.
            ColumnDeclaration::blob("content_hash").nullable(),
            // The row's Fingerprint256 (32-byte little-endian wire
            // format via `Fingerprint256::wire_bytes()`), computed by
            // DrawerStore at every insert and refreshed at every update
            // that can change a fingerprint input (adjectiveBitmap,
            // operationalBitmap, provenance, udcCode, wikidataQID — see
            // `EstateFingerprintFamilies::fingerprint`).
            // `fingerprints_captured_in`/`fingerprint_bit_series` read
            // this column directly instead of recomputing per call.
            // Deliberately `ColumnType::Blob`, NOT the native
            // `ColumnType::Fingerprint`/`TypedValue::Fingerprint` pair:
            // the Postgres backend's `to_param` (postgres.rs) binds
            // `TypedValue::Fingerprint` as `Option::<i64>::None` — a
            // silent-NULL stub — so using the native type here would
            // silently drop every fingerprint on a Postgres-backed
            // estate. `Blob` is fully wired on every backend (SQLite,
            // Postgres BYTEA, InMemory) today; DrawerStore encodes and
            // decodes the wire bytes explicitly. Nullable only so a row can
            // never fail a NOT NULL constraint if a future write path is
            // added without going through DrawerStore's refresh helper;
            // DrawerStore always populates it and treats a NULL/malformed
            // value at read time as a fail-loud LocusKitError, not a
            // silent fallback.
            ColumnDeclaration::blob("content_fingerprint").nullable(),
            // SSC facts (Encoder Rerank Program §6): the grammar-v1 fact
            // anchors of `content` as inner text without the `(*[` `]*)`
            // delimiters, pairs comma-separated (`kind: hobby, entity:
            // painting, place: brazil`). NULL when the content has no fact
            // anchors, and NULL after every content write — the statement
            // that bumps content_hash clears it — which is the enrichment
            // stage's "needs facts" predicate. Written by
            // `DrawerStore::set_ssc_facts`; read into the BM25 document and
            // the candidate row. A plain `drawers` column, so it rides the
            // sync manifest unchanged.
            ColumnDeclaration::text("ssc_facts").nullable(),
            // Subject trio: the one-sentence AI-facing summary. The three columns
            // are NULL together or populated together (one atomic UPDATE via
            // `set_subject_representation`); every write that touches `content`
            // NULLs all three in the same statement. NULL `subject` is the
            // backfill-eligibility predicate. The subject is RETURNED on recall
            // rows, never indexed or searched (ranking math is content-only by
            // ruling). `subject_pipeline_version` carries the producer provenance
            // tier ("ai-v1" / "minillm-v1"). No token-count column: the subject is
            // length-contracted at every producer boundary.
            ColumnDeclaration::text("subject").nullable(),
            ColumnDeclaration::text("subject_pipeline_version").nullable(),
            ColumnDeclaration::timestamp("subject_at").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: vec![
            // (adjectiveBitmap & 0x3F), the state cluster. Indexed for
            // the active-predecessor lookup in the supersession cascade
            // and for state-filtered reads. The state field is 6 bits
            // (raw values run to 33), so the mask is 0x3F, not 0xF — a
            // 4-bit mask aliases superseded/tombstoned onto active.
            GeneratedColumn::new(
                "g_state_cluster",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("adjectiveBitmap".to_string())),
                    Box::new(GeneratedExpression::Literal(0x3F)),
                ),
            ),
            // (provenance & 0xF), the provenance source type.
            GeneratedColumn::new(
                "g_provenance_source",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("provenance".to_string())),
                    Box::new(GeneratedExpression::Literal(0xF)),
                ),
            ),
            // (provenance >> 4) & 0x7, the provenance confirmation.
            GeneratedColumn::new(
                "g_provenance_confirmation",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::ShiftRight(
                        Box::new(GeneratedExpression::Column("provenance".to_string())),
                        4,
                    )),
                    Box::new(GeneratedExpression::Literal(0x7)),
                ),
            ),
            // (operationalBitmap & 0xF), the capture channel.
            GeneratedColumn::new(
                "g_operational_channel",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("operationalBitmap".to_string())),
                    Box::new(GeneratedExpression::Literal(0xF)),
                ),
            ),
        ],
        append_only: false,
        hashable: true,
    }
}
