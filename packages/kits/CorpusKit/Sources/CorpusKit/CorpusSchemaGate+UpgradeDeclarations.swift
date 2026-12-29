import PersistenceKit
import SynapseKit

extension CorpusSchemaGate {
    /// Every declaration the upgrade brings to current when the store records it
    /// below its declared version. The profiles come last: they carry no tables,
    /// so their rows move by version once the components are current.
    package static let upgradeDeclarations: [SchemaDeclaration] = {
#if CORPUSKIT_STANDALONE_PASSAGES
        let traitDeclarations = [CorpusIndexConfigurationStore.schemaDeclaration, CorpusPassagesStore.schemaDeclaration]
#else
        let traitDeclarations: [SchemaDeclaration] = []
#endif
        let components: [SchemaDeclaration] = [
            VectorStore.schemaDeclaration,
            VectorRepresentationClaims.schemaDeclaration,
            BasisStore.schemaDeclaration,
            CorpusProviderCountsStore.schemaDeclaration,
            RemovedSourceStore.schemaDeclaration,
            CorpusErasureStore.schemaDeclaration,
            CorpusSyncEngineStateStore.schemaDeclaration,
            InvertedIndexStore.schemaDeclaration,
            CorpusIndexStateStore.schemaDeclaration,
            CorpusProviderCoverageStore.schemaDeclaration,
            CorpusProviderConfigurationStore.schemaDeclaration,
            CorpusDocumentStore.schemaDeclaration,
        ]
        return components + traitDeclarations + [CorpusSchemaProfile.attachedDeclaration, CorpusSchemaProfile.standaloneDeclaration()]
    }()
}
