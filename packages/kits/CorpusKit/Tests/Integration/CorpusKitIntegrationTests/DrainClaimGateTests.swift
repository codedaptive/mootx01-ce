import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import CorpusKit

@Suite struct DrainClaimGateTests {
    @Test func closedGateHoldsTheContentDrainAndOpenGateResumesIt() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let ids = ["one", "two", "three"]
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for id in ids {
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
        try await engine.mountIngestQueue()
        try await engine.enqueueChangeBatch(changes)
        var asks = try #require(await gate.waitForAsks(atLeast: 1))
        asks = try #require(await gate.waitForAsks(atLeast: asks + 3))
        let held = try await engine.ingestQueueDepth()
        #expect(held.pending == 3)
        #expect(held.inFlight == 0)
        #expect(try await engine.indexedSourceIDs().isEmpty)
        #expect(await encoded.ids.isEmpty)
        await gate.open()
        for _ in 0..<2_000 {
            let depth = try await engine.ingestQueueDepth()
            let seen = await encoded.ids
            if depth.pending == 0 && depth.inFlight == 0 && Set(seen) == Set(ids) { break }
            asks = try #require(await gate.waitForAsks(atLeast: asks + 1))
        }
        let drained = try await engine.ingestQueueDepth()
        #expect(drained.pending == 0)
        #expect(drained.inFlight == 0)
        #expect(Set(await encoded.ids) == Set(ids))
        #expect(try await engine.indexedSourceIDs() == Set(ids))
        await engine.dropIngestQueue()
    }

    @Test func closedGateHoldsTheCorpusEncodeDrainAndOpenGateResumesIt() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let gate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        let encoded = DrainClaimEncodedIDs()
        await corpus.setOnEncoded { ids, _ in await encoded.append(ids) }
        try await corpus.mountIngestQueue()
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let ids = ["one", "two", "three"]
        for id in ids { try await corpus.enqueueIngest("fixture text \(id)", sourceID: id, now: now) }
        var asks = try #require(await gate.waitForAsks(atLeast: 1))
        asks = try #require(await gate.waitForAsks(atLeast: asks + 3))
        let held = try await corpus.ingestQueueDepth()
        #expect(held.pending == 3)
        #expect(held.inFlight == 0)
        #expect(try await corpus.indexedSourceIDs().isEmpty)
        #expect(await encoded.ids.isEmpty)
        await gate.open()
        for _ in 0..<2_000 {
            let depth = try await corpus.ingestQueueDepth()
            let seen = await encoded.ids
            if depth.pending == 0 && depth.inFlight == 0 && Set(seen) == Set(ids) { break }
            asks = try #require(await gate.waitForAsks(atLeast: asks + 1))
        }
        let drained = try await corpus.ingestQueueDepth()
        #expect(drained.pending == 0)
        #expect(drained.inFlight == 0)
        #expect(Set(await encoded.ids) == Set(ids))
        #expect(try await corpus.indexedSourceIDs() == Set(ids))
        await corpus.dropIngestQueue()
    }

    @Test func aBarrierWaitsWhileTheGateIsClosed() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let gate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        do {
            try await corpus.mountIngestQueue()
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            for id in ["one", "two", "three"] {
                try await corpus.enqueueIngest("fixture text \(id)", sourceID: id, now: now)
            }
            _ = try #require(await gate.waitForAsks(atLeast: 1))
            await #expect(throws: CorpusKitError.drainTimeout(pending: 3, inFlight: 0)) {
                try await corpus.awaitIngestDrain(timeout: .seconds(1))
            }
            let depth = try await corpus.ingestQueueDepth()
            #expect(depth.pending == 3)
            #expect(depth.inFlight == 0)
            #expect(try await corpus.indexedSourceIDs().isEmpty)
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }

    @Test func closedGateHoldsTheCorpusImportDrainAndOpenGateResumesIt() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let gate = DrainClaimGateStandIn()
        let corpus = try await Corpus(storage: storage, model: .deterministic, claimGate: gate)
        try await corpus.mountIngestQueue()
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let ids = ["one", "two", "three"]
        try await corpus.enqueueIngestBatchImport(ids.map { (text: "fixture text \($0)", sourceID: $0, now: now) })
        var asks = try #require(await gate.waitForAsks(atLeast: 1))
        asks = try #require(await gate.waitForAsks(atLeast: asks + 3))
        let held = try await corpus.importQueueDepth()
        #expect(held.pending == 3)
        #expect(held.inFlight == 0)
        #expect(try await corpus.indexedSourceIDs().isEmpty)
        await gate.open()
        for _ in 0..<2_000 {
            let depth = try await corpus.importQueueDepth()
            if depth.pending == 0 && depth.inFlight == 0 { break }
            asks = try #require(await gate.waitForAsks(atLeast: asks + 1))
        }
        let drained = try await corpus.importQueueDepth()
        #expect(drained.pending == 0)
        #expect(drained.inFlight == 0)
        #expect(try await corpus.indexedSourceIDs() == Set(ids))
        await corpus.dropIngestQueue()
    }
}
