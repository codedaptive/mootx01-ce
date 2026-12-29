// schema_declaration.rs: `CorpusProviderCountsStore::schema_declaration` and the table declarations it and its migrations share.

use super::CorpusProviderCountsStore;
use persistence_kit::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};

impl CorpusProviderCountsStore {
    /// Schema declaration for the maintained-counts table. Not append-only: an incremental update
    /// UPSERTs the (model_id, model_version) row.
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "CorpusKitCounts",
            4,
            vec![
                TableDeclaration::new(
                    "corpus_provider_counts",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        // BLOB: the provider-serialized raw counts bytes.
                        ColumnDeclaration::blob("counts"),
                        // INTEGER growth anchors — NOT Bool flags.
                        ColumnDeclaration::int("doc_count"),
                        ColumnDeclaration::int("vocab_size"),
                        // TIMESTAMP maps to TEXT ISO8601 (schema invariant) — never REAL.
                        ColumnDeclaration::timestamp("updated_at"),
                        // nullable entity ext slots forward-compat slot; nullable JSON; omitted on upsert in 1.0.
                        ColumnDeclaration::json("ext").nullable(),
                    ],
                    vec!["model_id".to_string(), "model_version".to_string()],
                ),
                TableDeclaration::new(
                    "corpus_provider_count_references",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        ColumnDeclaration::text("content_id"),
                        ColumnDeclaration::int("revision"),
                        ColumnDeclaration::text("digest"),
                        ColumnDeclaration::timestamp("updated_at"),
                        ColumnDeclaration::json("ext").nullable(),
                    ],
                    vec![
                        "model_id".to_string(),
                        "model_version".to_string(),
                        "content_id".to_string(),
                    ],
                ),
                Self::vocab_table(),
                Self::term_dictionary_table(),
                Self::term_payload_table(),
            ],
        )
        .with_migrations(vec![
            // v2 -> v3: create the term table. Additive only: no existing row is read,
            // rewritten, or moved. Transforming a large estate inside the open path is the
            // failure to avoid, so migrations here only CREATE tables.
            Migration {
                from_version: 2,
                to_version: 3,
                operations: vec![SchemaOperation::CreateTable(Self::vocab_table())],
            },
            // v3 -> v4: create the integer-keyed pair. CREATEs only; legacy-row drops belong to
            // `mootx01 upgrade`, never the open path.
            Migration {
                from_version: 3,
                to_version: 4,
                operations: vec![
                    SchemaOperation::CreateTable(Self::term_dictionary_table()),
                    SchemaOperation::CreateTable(Self::term_payload_table()),
                ],
            },
        ])
    }

    /// One row per unique term across all models (v4). Shared by the
    /// declaration and the v3->v4 migration.
    fn term_dictionary_table() -> TableDeclaration {
        TableDeclaration::new(
            "corpus_provider_term_dictionary",
            vec![
                // INTEGER PRIMARY KEY (rowid alias): ids allocated by
                // insertion, dense, stable for the life of the estate.
                ColumnDeclaration::int("term_id"),
                ColumnDeclaration::text("term"),
                // Bitmask of models that know this term (bit = the model's
                // registry integer). Multi-valued state — bitmask territory.
                ColumnDeclaration::int("models"),
            ],
            vec!["term_id".to_string()],
        )
    }

    /// Per-(model, term) payload bytes (v4). No model_version column: a
    /// version bump drops the model's rows and sets the reindex latch.
    /// Payload-side model bitmask REJECTED (design §2.3): single-valued key;
    /// a bitwise AND cannot use an index.
    fn term_payload_table() -> TableDeclaration {
        TableDeclaration::new(
            "corpus_provider_term_payload",
            vec![
                ColumnDeclaration::int("model_id"),
                ColumnDeclaration::int("term_id"),
                ColumnDeclaration::blob("vector"),
            ],
            vec!["model_id".to_string(), "term_id".to_string()],
        )
    }

    /// The term-keyed vocabulary table, shared by the declaration and its v2->v3 migration so
    /// the two cannot drift.
    fn vocab_table() -> TableDeclaration {
        TableDeclaration::new(
            "corpus_provider_vocab",
            vec![
                ColumnDeclaration::text("model_id"),
                ColumnDeclaration::text("model_version"),
                ColumnDeclaration::text("term"),
                // The provider's per-term payload, byte-identical to what the
                // blob format writes for this term (RandomIndexing: 2048
                // little-endian f32, 8192 bytes).
                ColumnDeclaration::blob("vector"),
                ColumnDeclaration::json("ext").nullable(),
            ],
            vec![
                "model_id".to_string(),
                "model_version".to_string(),
                "term".to_string(),
            ],
        )
    }
}
