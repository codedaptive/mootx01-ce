// CorpusProviderCountsStore+Schema.swift
// The maintained-counts schema declaration and its migrations.

import PersistenceKit

extension CorpusProviderCountsStore {

    /// Additive schema declaration for the maintained-counts table. Mirrors the
    /// BasisStore declaration pattern. `appendOnly` is false: an incremental
    /// update UPSERTs the existing (modelID, modelVersion) row, so the table
    /// holds at most one counts row per provider key. The `.json` `ext` slot is
    /// the nullable entity ext slots forward-compat reservation (written NULL / omitted in 1.0).
    /// v3 adds `corpus_provider_vocab`: one row per vocabulary term, so a
    /// provider's term→vector map is one row per term, not one blob whose size
    /// scales with vocabulary.
    ///
    /// `corpus_provider_counts.counts` holds the entire serialized map, so its size scales
    /// with vocabulary: 736,844,490 B at ~89.8K terms and 1,009,861,855 B at ~123K terms,
    /// past SQLite's 1e9 bind ceiling. Every incremental update rewrites the whole blob
    /// (O(N·vocab)), which is why persistence is batched.
    ///
    /// The change is ADDITIVE: a new table, not a reshape of `corpus_provider_counts`.
    /// ALTER TABLE cannot change a primary key, so the new table declares its key in the CREATE.
    ///
    /// There is deliberately NO bulk data migration. The read path prefers term rows
    /// and falls back to the legacy blob, so an upgraded estate keeps working and
    /// converts on its next write. No bulk transform runs in the open path.
    /// Current layout (v4): the integer-keyed pair below, used by all new writes. The
    /// term-keyed v3 shape is read for estates not yet re-persisted, never written.
    ///   - `corpus_provider_term_dictionary` — one row per unique term across
    ///     ALL models: `term_id INTEGER PK`, `term TEXT`, `models INTEGER`
    ///     (bitmask, bit = the model's registry integer). The string is stored
    ///     once; the bitmask answers "which models know this term" with no
    ///     join over a small table.
    ///   - `corpus_provider_term_payload` — PK `(model_id INTEGER,
    ///     term_id INTEGER)`, `vector BLOB`. No version column: a model
    ///     version bump drops its payload rows and sets the reindex latch —
    ///     the rebuild regenerates them (REINDEX_REQUIRED_MIGRATION_DESIGN §3).
    ///
    /// A bitmask on the payload's model field was considered and REJECTED
    /// (design §2.3): a payload row belongs to exactly one model, the key is
    /// single-valued, and a bitwise AND cannot use an index — it would turn a
    /// B-tree seek into a ~92K-row scan per model. The bitmask earns its keep
    /// only in the dictionary, where a term genuinely spans models.
    ///
    /// The v3→v4 migration is two CREATEs and nothing else: no read, no rewrite, no bulk
    /// transform in the open path.
    /// Legacy v3 vocab rows and legacy counts blobs are dropped by the
    /// `mootx01 upgrade` step, which then sets the reindex latch; the read
    /// path (`restoreCounts`) prefers the v4 pair and falls back to v3 rows / the legacy
    /// blob so an un-upgraded estate keeps working untouched.
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitCounts",
        version: 4,
        tables: [
            TableDeclaration(
                name: "corpus_provider_counts",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    // BLOB: the provider-serialized raw counts bytes.
                    .blob("counts", nullable: false),
                    // INTEGER growth anchors — NOT Bool flags.
                    .int("doc_count", nullable: false),
                    .int("vocab_size", nullable: false),
                    // TIMESTAMP maps to TEXT ISO8601 (schema invariant) — never REAL.
                    .timestamp("updated_at", nullable: false),
                    // nullable entity ext slots forward-compat slot; nullable, omitted on upsert in 1.0.
                    .json("ext", nullable: true)
                ],
                primaryKey: ["model_id", "model_version"]
                // appendOnly defaults to false: an update UPSERTs the row in place.
            ),
            TableDeclaration(
                name: "corpus_provider_count_references",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    .text("digest", nullable: false),
                    .timestamp("updated_at", nullable: false),
                    .json("ext", nullable: true)
                ],
                primaryKey: ["model_id", "model_version", "content_id"]
            ),
            // One row per vocabulary term. `vector` carries the provider's own
            // per-term bytes verbatim — the same bytes the blob format writes
            // for that term — so nothing recomputes and cross-port byte
            // equality is unaffected.
            //
            // `term` is stored as TEXT. The attached-mode profile guard about
            // text columns concerns canonical CONTENT text ownership and
            // erasure, not tokens: `iix_termfreqs` in the same profile is
            // already PRIMARY KEY (term TEXT, item_id) and maps each term to
            // the document containing it, which is strictly more revealing
            // than a de-duplicated vocabulary. Terms are also already
            // plaintext inside the existing blob.
            vocabTable,
            termDictionaryTable,
            termPayloadTable
        ],
        indices: [],
        migrations: [
            // v2 → v3: create the term table. Additive only: no existing row is read,
            // rewritten or moved.
            Migration(
                fromVersion: 2,
                toVersion: 3,
                operations: [.createTable(vocabTable)]
            ),
            // v3 → v4: create the integer-keyed pair. CREATEs only. The drop of legacy rows
            // happens in `mootx01 upgrade`, never at open, so the estate-open path has no bulk work.
            Migration(
                fromVersion: 3,
                toVersion: 4,
                operations: [
                    .createTable(termDictionaryTable),
                    .createTable(termPayloadTable)
                ]
            )
        ]
    )
}
