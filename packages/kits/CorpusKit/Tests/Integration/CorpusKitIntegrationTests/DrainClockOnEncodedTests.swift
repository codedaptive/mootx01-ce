// The content engine's onEncoded callback carries the injected drain-clock instant,
// not the batch's submission instant. Twin: rust/tests/integration/drain_clock_on_encoded_tests.rs.
// DrainTime is shared with the unit group's DrainTimestampParityTests (CorpusKitTestSupport).

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import Testing
@testable import CorpusKit

private actor DrainTimestampSink {
    private(set) var calls: [([String], String, Date)] = []
    func record(_ ids: [String], _ session: String, _ instant: Date) {
        calls.append((ids, session, instant))
    }
}

extension CorpusContentEngine {
    fileprivate func installTimestampTestQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}

@Suite("Drain clock onEncoded", .scratchDirectory)
struct DrainClockOnEncodedTests {
    @Test func onEncodedCarriesTheInjectedDrainClockInstant() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let documents = CorpusDocumentStore(storage: storage)
        let record = try await documents.put(DrainTime.textA, id: "a", now: DrainTime.first)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: documents)
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        await engine.installTimestampTestQueue(QueueKit(backend: PersistenceKitBackend(storage: queueStorage)))
        let fixed = Date(timeIntervalSince1970: 1_234_567.891)
        let sink = DrainTimestampSink()
        await engine.setDrainClock { fixed }
        await engine.setOnEncoded { ids, session, instant in
            await sink.record(ids, session, instant)
        }
        try await engine.enqueueChangeBatch([
            (.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, DrainTime.batch)
        ])
        #expect(try await engine.drainContentQueueOnce() == 1)
        let calls = await sink.calls
        try #require(!calls.isEmpty)
        for (_, _, instant) in calls {
            #expect(instant == fixed)
            #expect(instant != DrainTime.batch)
        }
    }
}
