import PersistenceKit

extension BasisStore {
    /// The one-row-per-basis metadata table, shared by the declaration and its
    /// v4 to v5 migration.
    static let basisMetaTable = TableDeclaration(
        name: "corpus_provider_basis_meta",
        columns: [
            .text("model_id", nullable: false),
            .text("model_version", nullable: false),
            .timestamp("trained_at", nullable: false),
            .int("trained_chunk_count", nullable: false)
        ],
        primaryKey: ["model_id", "model_version"])
}
