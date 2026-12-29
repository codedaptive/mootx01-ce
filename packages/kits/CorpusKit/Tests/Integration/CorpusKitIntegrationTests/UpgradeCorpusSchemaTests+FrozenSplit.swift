import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import PersistenceKit
import Testing
@testable import CorpusKit

extension UpgradeCorpusSchemaTests {
    @Test(arguments: [false, true])
    func frozenSplitVersions(_ standalone: Bool) {
        var expected: [(String, Int)] = [
            ("CorpusKitIndexState", 5),
            ("CorpusKitProviderCoverage", 1),
            ("CorpusKitProviderConfiguration", 1),
            ("InvertedIndexStore", 1),
            ("CorpusKitBasis", 5),
            ("CorpusKitCounts", 4),
        ]
        if standalone {
            expected.insert(contentsOf: [
                ("CorpusKitSyncEngineState", 1),
                ("CorpusKitDocuments", 2),
            ], at: 0)
#if CORPUSKIT_STANDALONE_PASSAGES
            expected.append(("CorpusKitIndexConfiguration", 1))
#endif
        }
        let components = standalone ? CorpusSplitComponents.standalone : CorpusSplitComponents.attached
        #expect(components.map(\.kitID) == expected.map { $0.0 })
        #expect(components.map(\.version) == expected.map { $0.1 })
        for (kitID, version) in expected {
            #expect(CorpusSplitComponents.frozen(kitID: kitID)?.version == version, "\(kitID)")
            #expect(CorpusSplitComponents.frozen(kitID: kitID)?.kitID == kitID, "\(kitID)")
        }
#if CORPUSKIT_STANDALONE_PASSAGES
        #expect(CorpusSplitComponents.frozen(kitID: "CorpusKitPassages")?.kitID == "CorpusKitPassages")
        #expect(CorpusSplitComponents.frozen(kitID: "CorpusKitPassages")?.version == 1)
#endif
    }

    @Test(arguments: [false, true])
    func preSplitBootstrapStampsFrozenSplitVersions(_ standalone: Bool) async throws {
        let storage = try makeScratchStorage()
        let legacy = standalone
            ? CorpusSchemaLegacyProfiles.standalone(passageIndexing: false)
            : CorpusSchemaLegacyProfiles.attached
        let components = standalone ? CorpusSchemaProfile.standaloneComponentDeclarations
            : CorpusSchemaProfile.attachedComponentDeclarations
#if CORPUSKIT_STANDALONE_PASSAGES
        let profileVersion = standalone ? 21 : 17
#else
        let profileVersion = standalone ? 20 : 17
#endif
        try await storage.migrate(to: legacy)
        #expect(try await storage.currentSchemaVersion(for: legacy.kitID) == profileVersion)
        for component in components {
            #expect(try await storage.currentSchemaVersion(for: component.kitID) == 0, "pre-split \(component.kitID)")
        }

        try await upgrade(storage)
        for component in components {
            #expect(try await storage.currentSchemaVersion(for: component.kitID) == component.version, "\(component.kitID)")
        }
        #expect(try await storage.currentSchemaVersion(for: legacy.kitID) == components.reduce(0) { $0 + $1.version })
        await storage.close()
    }
}
