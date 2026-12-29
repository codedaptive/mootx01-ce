import Testing
import PersistenceKit
@testable import CorpusKit
import CorpusKitProviders

/// Each table-owning declaration in this list has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration.ladderEndsAtDeclaredVersion`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. A new declaration joins this list.
@Suite("Schema ladders end at their declared versions")
struct SchemaLadderEndTests {

    @Test func everyLadderEndsAtItsDeclaredVersion() {
        let shipped: [(String, SchemaDeclaration)] = [
            ("BasisStore", BasisStore.schemaDeclaration),
            ("BundleStore", BundleStore.schemaDeclaration),
            ("CorpusDocumentStore", CorpusDocumentStore.schemaDeclaration),
            ("CorpusErasureStore", CorpusErasureStore.schemaDeclaration),
            ("CorpusIndexStateStore", CorpusIndexStateStore.schemaDeclaration),
            ("CorpusIngestAccountingSchema", CorpusIngestAccountingSchema.schemaDeclaration),
            ("CorpusProviderConfigurationStore", CorpusProviderConfigurationStore.schemaDeclaration),
            ("CorpusProviderCountsStore", CorpusProviderCountsStore.schemaDeclaration),
            ("CorpusProviderCoverageStore", CorpusProviderCoverageStore.schemaDeclaration),
            ("CorpusSyncEngineStateStore", CorpusSyncEngineStateStore.schemaDeclaration),
            ("InvertedIndexStore", InvertedIndexStore.schemaDeclaration),
            ("RemovedSourceStore", RemovedSourceStore.schemaDeclaration),
            ("WingLexiconStore.payload", WingLexiconStore.payloadSchemaDeclaration),
        ]
        #if CORPUSKIT_STANDALONE_PASSAGES
        let declarations = shipped + [
            ("CorpusIndexConfigurationStore", CorpusIndexConfigurationStore.schemaDeclaration),
        ]
        #else
        let declarations = shipped
        #endif
        for (name, declaration) in declarations {
            let end = declaration.migrations.map(\.toVersion).max()
            #expect(declaration.ladderEndsAtDeclaredVersion,
                    "\(name): declared \(declaration.version), ladder ends at \(end.map(String.init) ?? "none")")
        }
    }
}
