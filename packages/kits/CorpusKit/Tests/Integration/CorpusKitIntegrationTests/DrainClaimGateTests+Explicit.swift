import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import CorpusKit

extension DrainClaimGateTests {
    @Test func anExplicitDrainClaimsWhileTheGateIsClosed() async throws {
        let ids = ["one", "two", "three"]
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let corpusStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpusGate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: corpusStorage, models: [.deterministic], claimGate: corpusGate)
        try await corpus.mountIngestQueue()
        _ = try #require(await corpusGate.waitForAsks(atLeast: 1))
        for id in ids { try await corpus.enqueueIngest("fixture text \(id)", sourceID: id, now: now) }
        #expect(try await corpus.drainIngestQueueOnce() == 3)
        #expect(try await corpus.indexedSourceIDs() == Set(ids))
        #expect(try await corpus.ingestQueueDepth().pending == 0)
        await corpus.dropIngestQueue()

        let contentStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(contentStorage)
        let store = CorpusDocumentStore(storage: contentStorage)
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for id in ids {
            let record = try await store.put("fixture text \(id)", id: id, now: now)
            changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
        }
        let contentGate = DrainClaimGateStandIn()
        let engine = try await CorpusContentEngine(
            storage: contentStorage,
            configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: store, claimGate: contentGate)
        let encoded = DrainClaimEncodedIDs()
        await engine.setOnEncoded { ids, _, _ in await encoded.append(ids) }
        try await engine.mountIngestQueue()
        _ = try #require(await contentGate.waitForAsks(atLeast: 1))
        try await engine.enqueueChangeBatch(changes)
        #expect(try await engine.drainContentQueueOnce() == 3)
        #expect(try await engine.indexedSourceIDs() == Set(ids))
        #expect(Set(await encoded.ids) == Set(ids))
        #expect(try await engine.ingestQueueDepth().pending == 0)
        await engine.dropIngestQueue()
    }
}
