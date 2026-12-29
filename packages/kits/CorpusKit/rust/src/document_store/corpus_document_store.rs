// corpus_document_store.rs: `CorpusDocumentStore`, its schema declaration and constructor.

use persistence_kit::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage,
    TableDeclaration,
};
use std::sync::{Arc, Mutex};

/// Standalone canonical content authority over `corpus_documents`.
pub struct CorpusDocumentStore {
    pub(super) storage: Arc<dyn Storage>,
    /// Next journal sequence; loaded lazily from MAX(seq)+1 on first write
    /// so a reopened store continues the feed without gaps or reuse.
    pub(super) next_seq: Mutex<Option<i64>>,
}

impl CorpusDocumentStore {
    /// The standalone canonical-content schema (the standalone profile only).
    ///
    /// Version history:
    ///   v1 — Initial layout: (content_id, revision, digest, text,
    ///        created_at, updated_at) + corpus_content_changes journal.
    ///   v2 — Dual-text indexing:
    ///        adds `dense_text TEXT NULL` to corpus_documents. NULL means
    ///        "use the lexical `text` column for dense embedding too" —
    ///        the default for all standalone consumers that do not supply a
    ///        separate dense-composition representation. The migration is
    ///        purely additive; existing rows behave identically (NULL dense
    ///        text falls back to the lexical text everywhere).
    ///
    /// NOTE: the SQLite backend creates every table at the latest schema on
    /// open (CREATE TABLE IF NOT EXISTS) and does not replay Migration.operations
    /// for fresh DBs — the InMemory backend replays them (idempotently).
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "CorpusKitDocuments",
            2,
            vec![
                TableDeclaration::new(
                    "corpus_documents",
                    vec![
                        ColumnDeclaration::text("content_id"),
                        ColumnDeclaration::int("revision"),
                        ColumnDeclaration::text("digest"),
                        ColumnDeclaration::text("text"),
                        // Dense-composition text for the float vector lane. NULL
                        // means fall back to `text` for both BM25 and dense
                        // embedding. Non-NULL lets a caller supply a distinct
                        // representation while keeping the original text for
                        // BM25 and as the returned ranked payload.
                        ColumnDeclaration::text("dense_text").nullable(),
                        ColumnDeclaration::timestamp("created_at"),
                        ColumnDeclaration::timestamp("updated_at"),
                    ],
                    vec!["content_id".to_string()],
                ),
                TableDeclaration::new(
                    "corpus_content_changes",
                    vec![
                        ColumnDeclaration::int("seq"),
                        ColumnDeclaration::text("content_id"),
                        ColumnDeclaration::int("revision"),
                        // Digest of the upserted revision; NULL for removes.
                        ColumnDeclaration::text("digest").nullable(),
                        ColumnDeclaration::int("kind"),
                        ColumnDeclaration::timestamp("changed_at"),
                    ],
                    vec!["seq".to_string()],
                ),
            ],
        )
        .with_indices(vec![IndexDeclaration::new(
            "idx_corpus_content_changes_content",
            "corpus_content_changes",
            vec!["content_id".to_string()],
        )])
        .with_migrations(vec![
            // v1 -> v2: add the dense_text column. NULL means use the lexical `text` column,
            // as effective_dense_text() does, so rows written before this migration are unchanged.
            Migration {
                from_version: 1,
                to_version: 2,
                operations: vec![SchemaOperation::AddColumn {
                    table: "corpus_documents".to_string(),
                    column: ColumnDeclaration::text("dense_text").nullable(),
                }],
            },
        ])
    }

    pub fn new(storage: Arc<dyn Storage>) -> Self {
        CorpusDocumentStore {
            storage,
            next_seq: Mutex::new(None),
        }
    }
}
