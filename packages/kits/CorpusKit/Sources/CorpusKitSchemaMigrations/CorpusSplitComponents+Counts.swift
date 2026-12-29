import PersistenceKit

extension CorpusSplitComponents {

    /// The maintained-counts component at the split.
    static let counts = SchemaDeclaration(
        kitID: "CorpusKitCounts",
        version: 4,
        tables: [
            TableDeclaration(
                name: "corpus_provider_counts",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .blob("counts", nullable: false),
                    .int("doc_count", nullable: false),
                    .int("vocab_size", nullable: false),
                    .timestamp("updated_at", nullable: false),
                    .json("ext", nullable: true)
                ],
                primaryKey: ["model_id", "model_version"]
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
            TableDeclaration(
                name: "corpus_provider_vocab",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .text("term", nullable: false),
                    .blob("vector", nullable: false),
                    .json("ext", nullable: true)
                ],
                primaryKey: ["model_id", "model_version", "term"]
            ),
            TableDeclaration(
                name: "corpus_provider_term_dictionary",
                columns: [
                    .int("term_id", nullable: false),
                    .text("term", nullable: false),
                    // Bitmask of the models that know the term.
                    .int("models", nullable: false)
                ],
                primaryKey: ["term_id"]
            ),
            TableDeclaration(
                name: "corpus_provider_term_payload",
                columns: [
                    .int("model_id", nullable: false),
                    .int("term_id", nullable: false),
                    .blob("vector", nullable: false)
                ],
                primaryKey: ["model_id", "term_id"]
            )
        ]
    )
}
