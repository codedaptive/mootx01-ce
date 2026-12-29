// CorpusDocumentStore.swift
//
// The standalone canonical document store.
//
// In standalone mode CorpusKit is a complete RAG database that OWNS its
// canonical documents. This store realizes `CorpusContentStore` over two
// tables:
//
//   corpus_documents        — one row per canonical document:
//                             (content_id PK, revision, digest, text,
//                              created_at, updated_at). The ONLY place
//                             standalone CorpusKit persists verbatim text.
//   corpus_content_changes  — the durable change journal backing the
//                             cursor contract: (seq PK, content_id,
//                             revision, digest?, kind, changed_at). Rows
//                             carry identity/revision/digest only, never
//                             text. The cursor is the last consumed seq.
//
// Neither table exists in attached mode: no attached component declares a
// canonical content table (LocusKit Drawers are canonical, and the
// GLK adapter serves the same `CorpusContentSource` surface from them).

import Foundation
import PersistenceKit

/// Standalone canonical content authority over `corpus_documents`.
public actor CorpusDocumentStore: CorpusContentStore {

    /// Change kinds journaled in `corpus_content_changes.kind`.
    internal enum ChangeKind: Int64 {
        case upsert = 0
        case remove = 1
    }

    /// The standalone canonical-content schema: a component of the
    /// STANDALONE profile only
    /// (`CorpusSchemaProfile.standaloneComponentDeclarations`).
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
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitDocuments",
        version: 2,
        tables: [
            TableDeclaration(
                name: "corpus_documents",
                columns: [
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    .text("digest", nullable: false),
                    .text("text", nullable: false),
                    // Dense-composition text for the float vector lane. NULL
                    // means fall back to `text` for both BM25 and dense
                    // embedding. Non-NULL lets a caller supply a distinct
                    // representation (e.g. a stopword-stripped or summarised
                    // form) while keeping the original text for BM25 and
                    // as the returned ranked payload.
                    .text("dense_text", nullable: true),
                    .timestamp("created_at", nullable: false),
                    .timestamp("updated_at", nullable: false)
                ],
                primaryKey: ["content_id"]
            ),
            TableDeclaration(
                name: "corpus_content_changes",
                columns: [
                    .int("seq", nullable: false),
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    // Digest of the upserted revision; NULL for removes.
                    .text("digest", nullable: true),
                    .int("kind", nullable: false),
                    .timestamp("changed_at", nullable: false)
                ],
                primaryKey: ["seq"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_corpus_content_changes_content",
                table: "corpus_content_changes",
                columns: ["content_id"]
            )
        ],
        migrations: [
            // v1 → v2: add dense_text column (additive; NULL = use lexical text).
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "corpus_documents",
                           column: .text("dense_text", nullable: true))
            ])
        ]
    )

    internal let storage: any Storage
    /// Next journal sequence. Loaded lazily from MAX(seq)+1 on first write
    /// so a reopened store continues the feed without gaps or reuse.
    internal var nextSeq: Int64?

    public init(storage: any Storage) {
        self.storage = storage
    }
}
