// Same native source/query inputs across opt-in profiles; no semantic adoption claim.
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
import Foundation
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

private struct P02NativeFixture: Decodable {
    struct Source: Decodable { let key: String; let text: String; let wing: String }
    let query: String; let sources: [Source]
    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P01-signal-only.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

private let p02SourceIDs: [String: String] = [
    "semantic-only": "02000000-0000-4000-8000-000000000001",
    "lexical-decoy": "02000000-0000-4000-8000-000000000002",
    "out-of-scope": "02000000-0000-4000-8000-000000000003",
    "noise-one": "02000000-0000-4000-8000-000000000004",
    "noise-two": "02000000-0000-4000-8000-000000000005",
]

@Suite("P02 native representation readers and persisted RI bases", .serialized)
struct P02RepresentationRecallTests {
    @Test("Q02 uses each native representation with identical source IDs, access scope and explicit receipts")
    func nativeProfileReaders() async throws {
        let fixture = try P02NativeFixture.load()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let ids = p02SourceIDs
        let allowed = Set(fixture.sources.filter { $0.wing == "Engineering" }.compactMap { ids[$0.key] })
        var profileGenerations: Set<String> = []
        for profile in RIRepresentation.allCases {
            // One estate per profile, so each profile's attached corpus indexes
            // the same drawers on its own storage and its vectors are its own.
            let (kit, handle, backing) = try await openNativeEstate(fixture, now: now)
            let corpus = try await attachedCorpus(kit, handle,
                models: [.randomIndexing(provider: RandomIndexingProvider(representation: profile))])
            for source in fixture.sources {
                try await corpus.indexContent(id: try #require(ids[source.key]), now: now)
            }
            try await corpus.reindex(now: now)
            try await kit.registerCorpus(corpus, for: handle)
            if profile != .fp32_2048 {
                let farthest = await corpus.floatFarthestPerSignal(query: fixture.query, limit: 4)
                let farthestOutcome = try #require(farthest.first { $0.modelID == profile.modelID }?.outcome)
                #expect(isStoreError(farthestOutcome), "int8 farthest reads must expose the unsupported float lane")
                let nonCosine = await corpus.floatNearestPerSignal(query: fixture.query, limit: 4, metric: .l2)
                let nonCosineOutcome = try #require(nonCosine.first { $0.modelID == profile.modelID }?.outcome)
                #expect(isStoreError(nonCosineOutcome), "int8 non-cosine reads must expose the unsupported float lane")
            }
            let basis = try #require(await corpus.providerGenerations().first { $0.modelID == profile.modelID }?.basisDigest)
            #expect(!basis.isEmpty)
            profileGenerations.insert(basis)
            let vectors = VectorStore(storage: backing)
            var payloadBytes = 0
            for source in fixture.sources {
                let sourceID = try #require(ids[source.key])
                let payload = try #require(try await vectors.getPayload(itemID: sourceID,
                    vectorIndex: 1, modelID: profile.modelID))
                #expect(payload.kind == profile.kind && payload.dim == UInt32(profile.dimensions))
                try profile.validate(payload)
                payloadBytes += payload.bytes.count
            }
            let started = Date()
            let result = try await kit.querySignal(handle, .init(query: fixture.query,
                signal: .init(kind: .dense, model: profile.modelID, scope: .estate), mode: "only",
                filter: .all([.unconfirmed, .inWing("Engineering")]), limit: 4, budget: 16))
            let elapsed = Date().timeIntervalSince(started) * 1000
            #expect(!result.items.isEmpty)
            #expect(result.items.allSatisfy { allowed.contains($0.id) })
            #expect(result.readReceipt.availability == "available")
            #expect(result.readReceipt.resolvedModelID == profile.modelID)
            #expect(result.readReceipt.representation == (profile == .fp32_2048 ? "fp32" : profile.rawValue))
            #expect(result.readReceipt.generation == basis)
            #expect(result.readReceipt.candidateOrigin == "selected_signal" && result.readReceipt.fallback == "none")
            let ranks = result.items.compactMap { item in fixture.sources.first { ids[$0.key] == item.id }?.key }
            let report: [String: Any] = ["profile": profile.rawValue, "sourceCount": fixture.sources.count,
                "query": fixture.query, "limit": 4, "budget": 16, "rankedFixtureKeys": ranks,
                "numericPayloadBytes": payloadBytes, "queryMilliseconds": elapsed]
            print("P02_NATIVE_COMPARISON " + String(decoding: try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys]), as: UTF8.self))
            let empty = try await kit.querySignal(handle, .init(query: fixture.query,
                signal: .init(kind: .dense, model: profile.modelID, scope: .estate), mode: "only",
                filter: .inWing("No such authorized wing"), limit: 4, budget: 16))
            #expect(empty.items.isEmpty)
            #expect(empty.readReceipt.generation == basis && empty.readReceipt.fallback == "none")
            try await kit.close(handle)
        }
        #expect(profileGenerations.count == 3, "profile identity participates in persisted basis identity")
    }

    /// A fresh estate holding every fixture source as a drawer under its
    /// stable id: each source is captured into its wing (so the node tree
    /// places it), re-filed under the stable id, and the capture expunged.
    private func openNativeEstate(_ fixture: P02NativeFixture, now: Date) async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage) {
        let owner = OwnerCredentials(ownerIdentifier: "p02-native-owner")
        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: estate, owner: owner, now: now)
        let locusStore = try await DrawerStore(storage: estate, now: now)
        let kit = GeniusLocusKit(); let handle = try await kit.open(storage: estate, owner: owner, now: now)
        for (index, source) in fixture.sources.enumerated() {
            let captured = try await kit.capture(handle, CaptureFrame(content: source.text, channel: .typed,
                room: "p02-native", latticeAnchor: .udc("000"), addedBy: "p02-tests",
                embeddingModelID: RIRepresentation.fp32_2048.modelID, wing: source.wing), now: now.addingTimeInterval(TimeInterval(index)))
            let id = try #require(p02SourceIDs[source.key])
            let stableDrawer = Drawer(id: id, content: captured.content,
                parentNodeId: captured.parentNodeId, sourceFile: captured.sourceFile,
                chunkIndex: captured.chunkIndex, addedBy: captured.addedBy, filedAt: captured.filedAt,
                eventTime: captured.eventTime, embeddingModelID: captured.embeddingModelID,
                tombstonedAt: captured.tombstonedAt, removedByBatch: captured.removedByBatch,
                provenance: captured.provenance, adjectiveBitmap: captured.adjectiveBitmap,
                operationalBitmap: captured.operationalBitmap, lineageID: UUID(uuidString: id)!,
                udcCode: captured.udcCode, udcFacets: captured.udcFacets,
                wikidataQID: captured.wikidataQID, wikidataQidsSecondary: captured.wikidataQidsSecondary,
                sscFacts: captured.sscFacts, subject: captured.subject,
                subjectPipelineVersion: captured.subjectPipelineVersion, subjectAt: captured.subjectAt)
            try await locusStore.addDrawer(stableDrawer, now: now)
            _ = try await locusStore.expungeGated(drawerId: captured.id, changedBy: "p02-tests",
                reason: "Remove temporary capture used to resolve the fixture room", now: now)
        }
        return (kit, handle, estate)
    }

    private func isStoreError(_ outcome: FloatLaneOutcome) -> Bool {
        if case .storeError = outcome { return true }
        return false
    }

}
