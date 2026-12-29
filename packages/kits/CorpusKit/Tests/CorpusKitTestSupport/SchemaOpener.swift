import CorpusKit
import PersistenceKit
import SynapseKit
import Testing

package enum SchemaOpener: String, CaseIterable, Sendable, CustomTestStringConvertible {
    case corpus, attachedEngine, standaloneEngine

    package var testDescription: String { rawValue }

    package var declarations: [SchemaDeclaration] {
        switch self {
        case .corpus:
            [BundleStore.schemaDeclaration, VectorStore.schemaDeclaration, BasisStore.schemaDeclaration,
             CorpusProviderCountsStore.schemaDeclaration, RemovedSourceStore.schemaDeclaration,
             CorpusErasureStore.schemaDeclaration, CorpusSyncEngineStateStore.schemaDeclaration,
             InvertedIndexStore.schemaDeclaration]
        case .attachedEngine:
            CorpusSchemaProfile.attachedComponentDeclarations
                + [CorpusSchemaProfile.attachedDeclaration, VectorStore.schemaDeclaration,
                   VectorRepresentationClaims.schemaDeclaration]
        case .standaloneEngine:
            CorpusSchemaProfile.standaloneComponentDeclarations
                + [CorpusSchemaProfile.standaloneDeclaration(), VectorStore.schemaDeclaration,
                   VectorRepresentationClaims.schemaDeclaration]
        }
    }

    package func open(_ storage: any Storage) async throws {
        switch self {
        case .corpus:
            _ = try await Corpus(storage: storage, models: [.deterministic])
        case .attachedEngine:
            _ = try await CorpusContentEngine(
                storage: storage,
                configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
                source: DenseTestSource([]), models: [.deterministic])
        case .standaloneEngine:
            _ = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        }
    }
}

/// Open the attached profile's tables in `storage`: each component, then the profile.
public func migrateAttachedProfile(_ storage: any Storage) async throws {
    for component in CorpusSchemaProfile.attachedComponentDeclarations {
        try await storage.migrate(to: component)
    }
    try await storage.migrate(to: CorpusSchemaProfile.attachedDeclaration)
}

/// Open the standalone profile's tables in `storage`: each component, the passage
/// table when `passageIndexing` is true, then the profile. Only a build with the
/// `StandalonePassages` trait may pass true.
public func migrateStandaloneProfile(_ storage: any Storage, passageIndexing: Bool = false) async throws {
    for component in CorpusSchemaProfile.standaloneComponentDeclarations {
        try await storage.migrate(to: component)
    }
#if CORPUSKIT_STANDALONE_PASSAGES
    if passageIndexing { try await storage.migrate(to: CorpusPassagesStore.schemaDeclaration) }
#else
    precondition(!passageIndexing, "standalone passage indexing is not compiled in this build")
#endif
    try await storage.migrate(to: CorpusSchemaProfile.standaloneDeclaration())
}

/// The attached profile as a pre-split store records it: every component's tables
/// and indices under the profile's kit ID, at version 17, with no steps.
public func preSplitAttachedDeclaration() -> SchemaDeclaration {
    let components = CorpusSchemaProfile.attachedComponentDeclarations
    return SchemaDeclaration(
        kitID: "CorpusKitAttached", version: 17,
        tables: components.flatMap(\.tables), indices: components.flatMap(\.indices))
}
