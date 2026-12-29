// A Corpus's onEncoded callback carries the injected drain-clock instant. Twin:
// rust/tests/integration/corpus_on_encoded_drain_clock_tests.rs. fixedNow is shared with the
// unit group's CorpusIngestQueueTests (CorpusKitTestSupport).

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import Testing

@testable import CorpusKit

private actor EncodedInstantSink {
    private(set) var calls: [([String], Date)] = []
    func record(_ ids: [String], _ instant: Date) { calls.append((ids, instant)) }
}

extension Corpus {
    fileprivate func installTimestampTestQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}

@Suite("Corpus onEncoded drain clock", .serialized, .scratchDirectory)
struct CorpusOnEncodedDrainClockTests {
    @Test func corpusOnEncodedCarriesTheInjectedDrainClockInstant() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpus = try await Corpus(storage: storage)
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        await corpus.installTimestampTestQueue(QueueKit(backend: PersistenceKitBackend(storage: queueStorage)))
        let fixed = Date(timeIntervalSince1970: 1_234_567.891)
        let sink = EncodedInstantSink()
        await corpus.setDrainClock { fixed }
        await corpus.setOnEncoded { ids, instant in await sink.record(ids, instant) }
        try await corpus.enqueueIngest("alpha content one", sourceID: "src-A", now: fixedNow)
        #expect(try await corpus.drainIngestQueueOnce() == 1)
        let calls = await sink.calls
        try #require(!calls.isEmpty)
        for (_, instant) in calls {
            #expect(instant == fixed)
        }
    }
}
