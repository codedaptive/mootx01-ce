import PersistenceKit

extension CorpusSchemaProfile {
    /// The declarations that own the attached profile's tables, in open order.
    /// A caller opens each of them, then `attachedDeclaration`.
    public static var attachedComponentDeclarations: [SchemaDeclaration] {
        [
            CorpusIndexStateStore.schemaDeclaration,
            CorpusProviderCoverageStore.schemaDeclaration,
            CorpusProviderConfigurationStore.schemaDeclaration,
            InvertedIndexStore.schemaDeclaration,
            BasisStore.schemaDeclaration,
            CorpusProviderCountsStore.schemaDeclaration,
        ]
    }
}
