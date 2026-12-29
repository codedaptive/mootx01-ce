import CorpusKitTestSupport
import Foundation
import PersistenceKitSQLite
import QueueKit
import Synchronization
import Testing
@testable import CorpusKit

extension DrainClaimGateTests {
    @Test(.scratchDirectory)
    func aClosedGateWorkerHoldsNoLeaseSoAnOpenPeerDrains() async throws {
        let storageA = try makeScratchStorage()
        try await migrateStandaloneProfile(storageA)
        let storageB = try SQLiteStorage(configuration: storageA.configuration)
        try await storageB.openExisting(schema: CorpusSchemaProfile.standaloneDeclaration())
        let storeA = CorpusDocumentStore(storage: storageA)
        let storeB = CorpusDocumentStore(storage: storageB)
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let sibling = try storageA.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(),
                               stream: "encode", instanceToken: "probe")
        let gate = DrainClaimGateStandIn(sampler: { probe.isHeldByOther(now: Date()) })
        let engineA = try await CorpusContentEngine(
            storage: storageA, configuration: configuration, source: storeA,
            models: [.deterministic], claimGate: gate)
        let engineB = try await CorpusContentEngine(
            storage: storageB, configuration: configuration, source: storeB,
            models: [.deterministic])
        let encoded = DrainClaimEncodedIDs()
        await engineB.setOnEncoded { ids, _, _ in await encoded.append(ids) }
        do {
            try await engineA.mountIngestQueue()
            _ = try #require(await gate.waitForAsks(atLeast: 3))
            let samples = await gate.samples
            #expect(samples.count >= 3)
            #expect(!samples.contains(true))
            try await engineB.mountIngestQueue()
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            let ids = ["one", "two", "three"]
            var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
            for id in ids {
                let record = try await storeB.put("fixture text \(id)", id: id, now: now)
                changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
            }
            try await engineB.enqueueChangeBatch(changes)
            let seen = await encoded.waitFor(Set(ids))
            #expect(seen == Set(ids))
        } catch {
            await engineA.dropIngestQueue()
            await engineB.dropIngestQueue()
            throw error
        }
        await engineA.dropIngestQueue()
        await engineB.dropIngestQueue()
    }

#if DEBUG
    @Test(.scratchDirectory)
    func aHolderReleasesTheLeaseWhenItsGateCloses() async throws {
        let storageA = try makeScratchStorage()
        try await migrateStandaloneProfile(storageA)
        let storageB = try SQLiteStorage(configuration: storageA.configuration)
        try await storageB.openExisting(schema: CorpusSchemaProfile.standaloneDeclaration())
        let storeA = CorpusDocumentStore(storage: storageA)
        let storeB = CorpusDocumentStore(storage: storageB)
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let sibling = try storageA.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(),
                               stream: "encode", instanceToken: "probe")
        let gate = DrainClaimGateStandIn(open: true, sampler: { probe.isHeldByOther(now: Date()) })
        let engineA = try await CorpusContentEngine(
            storage: storageA, configuration: configuration, source: storeA,
            models: [.deterministic], claimGate: gate)
        let engineB = try await CorpusContentEngine(
            storage: storageB, configuration: configuration, source: storeB,
            models: [.deterministic])
        let encodedA = DrainClaimEncodedIDs()
        let encodedB = DrainClaimEncodedIDs()
        let workerAtClose = Mutex<Int?>(nil)
        await engineA.setOnEncoded { ids, _, _ in
            if workerAtClose.withLock({ $0 == nil }) {
                let asks = await gate.closeForWorker()
                workerAtClose.withLock { if $0 == nil { $0 = asks } }
            }
            await encodedA.append(ids)
        }
        await engineB.setOnEncoded { ids, _, _ in await encodedB.append(ids) }
        await engineA.setDrainLeaseObserver { _ in gate.identifyCurrentWorker() }
        do {
            try await engineA.mountIngestQueue()
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            let first = try await storeA.put("fixture text first", id: "first", now: now)
            try await engineA.enqueueChangeBatch([
                (.upsert(id: first.id, revision: first.revision, digest: first.digest), nil, now)
            ])
            _ = try #require(await encodedA.waitFor(["first"]) == ["first"])
            let closedAt = try #require(workerAtClose.withLock { $0 })
            _ = try #require(await gate.waitForWorkerAsks(atLeast: closedAt + 3))
            let samples = await gate.workerSamples
            try #require(samples.count >= closedAt + 3)
            #expect(Array(samples[closedAt..<closedAt + 3]) == [true, true, false])
            #expect(!probe.isHeldByOther(now: Date()))
            try await engineB.mountIngestQueue()
            let ids = ["one", "two", "three"]
            var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
            for id in ids {
                let record = try await storeB.put("fixture text \(id)", id: id, now: now)
                changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
            }
            try await engineB.enqueueChangeBatch(changes)
            #expect(await encodedB.waitFor(Set(ids)) == Set(ids))
            #expect(await encodedA.ids == ["first"])
        } catch {
            await engineA.dropIngestQueue()
            await engineB.dropIngestQueue()
            throw error
        }
        await engineA.dropIngestQueue()
        await engineB.dropIngestQueue()
    }
#endif
}
