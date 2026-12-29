// ContentDrainStateReadTests.swift — a claimed batch reads its index state once.
//
// The drain's durable idempotence gate needs every upsert's checkpoint. It
// reads them for the whole claimed batch in one batched indexed statement
// before the per-record loop, never one query per record.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension CorpusContentEngine {
    /// Install a queue without mounting the drain worker, so a test drives
    /// each pass by hand.
    fileprivate func _testInstallStateReadQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}

@Suite("Content drain: index state reads", .serialized)
struct ContentDrainStateReadTests {

    @Test("a drained batch reads its checkpoints in one statement and a replay writes nothing")
    func batchReadsStateOnce() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: store)
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        await engine._testInstallStateReadQueue(queue)

        let count = 6
        let base = Date(timeIntervalSinceReferenceDate: 1_500_000)
        var records: [CorpusContentRecord] = []
        for n in 0..<count {
            records.append(try await store.put(
                "state read record number \(n) bravo", id: "drawer-\(n)", now: base))
        }
        for (n, record) in records.enumerated() {
            try await engine.enqueueChange(
                .upsert(id: record.id, revision: record.revision, digest: record.digest),
                cursor: nil, writeInstant: base.addingTimeInterval(Double(n)))
        }

        let before = await engine._indexStateReadStatements()
        let pass = try await engine.drainContentPassOnce()
        #expect(pass.claimed == count)
        let afterFirst = await engine._indexStateReadStatements()
        #expect(afterFirst - before == 1, "one claimed batch is one checkpoint read, not one per record")
        #expect(try await engine.indexedContentIDs().count == count, "every record is indexed")

        // The same revisions again: the pre-read checkpoints short-circuit every
        // record exactly as the per-record read did, in one read.
        for (n, record) in records.enumerated() {
            try await engine.enqueueChange(
                .upsert(id: record.id, revision: record.revision, digest: record.digest),
                cursor: nil, writeInstant: base.addingTimeInterval(100 + Double(n)))
        }
        let replay = try await engine.drainContentPassOnce()
        #expect(replay.claimed == count)
        let afterReplay = await engine._indexStateReadStatements()
        #expect(afterReplay - afterFirst == 1, "the replay batch is one read too")
        #expect(try await engine.indexedContentIDs().count == count)
    }
}
