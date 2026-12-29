import PersistenceKit

extension CorpusSchemaProfile {
    /// The declarations that own the standalone profile's tables, in open order.
    /// A caller opens each of them, then `standaloneDeclaration()`.
    ///
    /// The list depends only on the build: with the `StandalonePassages` trait it
    /// ends with the index configuration. The passage table is not in it, because
    /// `CorpusPassagesStore` is opened only when passage indexing is on.
    public static var standaloneComponentDeclarations: [SchemaDeclaration] {
#if CORPUSKIT_STANDALONE_PASSAGES
        let traitComponents = [CorpusIndexConfigurationStore.schemaDeclaration]
#else
        let traitComponents: [SchemaDeclaration] = []
#endif
        return [
            CorpusSyncEngineStateStore.schemaDeclaration,
            CorpusDocumentStore.schemaDeclaration,
            CorpusIndexStateStore.schemaDeclaration,
            CorpusProviderCoverageStore.schemaDeclaration,
            CorpusProviderConfigurationStore.schemaDeclaration,
            InvertedIndexStore.schemaDeclaration,
            BasisStore.schemaDeclaration,
            CorpusProviderCountsStore.schemaDeclaration,
        ] + traitComponents
    }
}
