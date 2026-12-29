// CorpusProviderCountsStore+Tables.swift
// The term tables shared by the schema declaration and its migrations.

import PersistenceKit

extension CorpusProviderCountsStore {

    /// One row per unique term across all models (v4). Shared by the
    /// declaration and the v3→v4 migration so the two can never drift apart.
    static let termDictionaryTable = TableDeclaration(
        name: "corpus_provider_term_dictionary",
        columns: [
            // INTEGER PRIMARY KEY: SQLite rowid alias — term ids are allocated
            // by insertion, dense, and stable for the life of the estate.
            .int("term_id", nullable: false),
            .text("term", nullable: false),
            // Bitmask of models that know this term: bit = the model's
            // registry integer (see `modelRegistry`). INTEGER state, not a
            // Bool column — multi-valued membership is what bitmasks are for.
            .int("models", nullable: false)
        ],
        primaryKey: ["term_id"]
    )

    /// Per-(model, term) payload bytes (v4). `vector` carries the provider's
    /// own per-term bytes verbatim (for RandomIndexing: 2048 little-endian
    /// f32, 8192 bytes) — nothing recomputes, cross-port byte equality holds.
    /// No model_version column: a version bump drops the model's rows and
    /// sets the reindex latch instead of versioning them in place.
    static let termPayloadTable = TableDeclaration(
        name: "corpus_provider_term_payload",
        columns: [
            .int("model_id", nullable: false),
            .int("term_id", nullable: false),
            .blob("vector", nullable: false)
        ],
        primaryKey: ["model_id", "term_id"]
    )

    /// The term-keyed vocabulary table, shared by the declaration and its
    /// v2→v3 migration so the two can never drift apart.
    static let vocabTable = TableDeclaration(
        name: "corpus_provider_vocab",
        columns: [
            .text("model_id", nullable: false),
            .text("model_version", nullable: false),
            .text("term", nullable: false),
            // The provider's per-term payload, byte-identical to what the
            // blob format writes for this term (for RandomIndexing: 2048
            // little-endian f32, 8192 bytes).
            .blob("vector", nullable: false),
            .json("ext", nullable: true)
        ],
        primaryKey: ["model_id", "model_version", "term"]
    )
}
