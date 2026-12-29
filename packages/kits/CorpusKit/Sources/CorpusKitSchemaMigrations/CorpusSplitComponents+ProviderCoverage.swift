import PersistenceKit

extension CorpusSplitComponents {

    /// The provider-coverage component at the split.
    static let providerCoverage = SchemaDeclaration(
        kitID: "CorpusKitProviderCoverage",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_provider_coverage",
                columns: [
                    .text("content_id", nullable: false),
                    .text("model_id", nullable: false),
                    .text("basis_digest", nullable: false),
                    .timestamp("updated_at", nullable: false)
                ],
                primaryKey: ["content_id", "model_id"]
            )
        ]
    )
}
