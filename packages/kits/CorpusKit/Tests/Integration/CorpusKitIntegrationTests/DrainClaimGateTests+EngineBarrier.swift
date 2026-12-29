import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import CorpusKit

extension DrainClaimGateTests {
    @Test func anEngineBarrierWaitsWhileTheGateIsClosed() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for id in ["one", "two", "three"] {
            let record = try await store.put("fixture text \(id)", id: id, now: now)
            changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
        }
        let gate = DrainClaimGateStandIn()
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: store, claimGate: gate)
        let encoded = DrainClaimEncodedIDs()
        await engine.setOnEncoded { ids, _, _ in await encoded.append(ids) }
        do {
            try await engine.mountIngestQueue()
            try await engine.enqueueChangeBatch(changes)
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            await #expect(throws: CorpusKitError.drainTimeout(pending: 3, inFlight: 0)) {
                try await engine.awaitIngestDrain(timeout: .seconds(1))
            }
            let depth = try await engine.ingestQueueDepth()
            #expect(depth.pending == 3)
            #expect(depth.inFlight == 0)
            #expect(await encoded.ids.isEmpty)
            #expect(try await engine.indexedSourceIDs().isEmpty)
        } catch {
            await engine.dropIngestQueue()
            throw error
        }
        await engine.dropIngestQueue()
    }
}
