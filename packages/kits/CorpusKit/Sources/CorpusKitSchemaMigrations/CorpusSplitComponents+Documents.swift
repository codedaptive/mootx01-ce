import PersistenceKit

extension CorpusSplitComponents {

    /// The standalone canonical-content component at the split.
    static let documents = SchemaDeclaration(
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
        ]
    )
}
