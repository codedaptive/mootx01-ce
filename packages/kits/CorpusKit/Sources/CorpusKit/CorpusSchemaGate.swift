import PersistenceKit
import SynapseKit

package enum CorpusSchemaGate {
    static let corpusDeclarations: [SchemaDeclaration] = [
        BundleStore.schemaDeclaration,
        VectorStore.schemaDeclaration,
        BasisStore.schemaDeclaration,
        CorpusProviderCountsStore.schemaDeclaration,
        RemovedSourceStore.schemaDeclaration,
        CorpusErasureStore.schemaDeclaration,
        CorpusSyncEngineStateStore.schemaDeclaration,
        InvertedIndexStore.schemaDeclaration,
    ]

    package typealias FormerKitID = (former: String, current: String)

    static let vectorStoreFormerKitIDs = formerIDs(VectorStore.formerKitIDs, current: VectorStore.kitID)

    package static let vectorFormerKitIDs = vectorStoreFormerKitIDs
        + formerIDs(VectorRepresentationClaims.formerKitIDs, current: VectorRepresentationClaims.kitID)

    static func formerIDs(_ former: [String], current: String) -> [FormerKitID] {
        former.map { (former: $0, current: current) }
    }

    /// What an engine opens, in order: the profile's components, the passage table
    /// when a standalone engine indexes token windows, the profile's version row,
    /// then the vector store and its claims.
    static func engineDeclarations(_ configuration: CorpusContentConfiguration) -> [SchemaDeclaration] {
        let vectors = [VectorStore.schemaDeclaration, VectorRepresentationClaims.schemaDeclaration]
        switch configuration.mode {
        case .attached:
            return CorpusSchemaProfile.attachedComponentDeclarations
                + [CorpusSchemaProfile.attachedDeclaration] + vectors
        case .standalone:
            return CorpusSchemaProfile.standaloneComponentDeclarations + passageDeclarations(configuration.indexUnit)
                + [CorpusSchemaProfile.standaloneDeclaration()] + vectors
        }
    }

    private static func passageDeclarations(_ indexUnit: CorpusIndexUnitPolicy) -> [SchemaDeclaration] {
#if CORPUSKIT_STANDALONE_PASSAGES
        if case .tokenWindows = indexUnit { return [CorpusPassagesStore.schemaDeclaration] }
#endif
        return []
    }

    static func openCurrent(
        storage: any Storage, declarations: [SchemaDeclaration], formerKitIDs: [FormerKitID]
    ) async throws {
        var versions: [String: Int] = [:]
        func version(_ kitID: String) async throws -> Int {
            if let stored = versions[kitID] { return stored }
            let stored = try await ledgerVersion(storage, kitID)
            versions[kitID] = stored
            return stored
        }

        if let below = try await belowCurrent(
            declarations: declarations, formerKitIDs: formerKitIDs, version: version
        ) {
            throw CorpusKitError.migrationRequired(stored: below.stored, required: below.required)
        }
        for declaration in declarations {
            try await storeUnavailable("corpus schema \(declaration.kitID) open") {
                if versions[declaration.kitID] == 0 {
                    try await storage.migrate(to: declaration)
                } else {
                    try await storage.openExisting(schema: declaration)
                }
            }
        }
    }

    package static func ledgerVersion(_ storage: any Storage, _ kitID: String) async throws -> Int {
        try await storeUnavailable("corpus schema \(kitID) version read") {
            try await storage.currentSchemaVersion(for: kitID)
        }
    }

    package static func storeUnavailable<T>(_ context: String, _ body: () async throws -> T) async throws -> T {
        do {
            return try await body()
        } catch {
            throw CorpusKitError.storeUnavailable("\(context): \(error)")
        }
    }
}
