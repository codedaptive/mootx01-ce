import PersistenceKit

extension CorpusSplitComponents {

    /// The provider-configuration component at the split.
    static let providerConfiguration = SchemaDeclaration(
        kitID: "CorpusKitProviderConfiguration",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_provider_configuration",
                columns: [
                    .int("singleton_id", nullable: false),
                    .text("generation_token", nullable: false),
                    .timestamp("updated_at", nullable: false)
                ],
                primaryKey: ["singleton_id"]
            )
        ]
    )
}
