import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import Testing
@testable import CorpusKit

@Suite("Content drain once: late busy errors")
struct ContentDrainOnceLateBusyTests {
    @Test(arguments: ["iix_termfreqs", "corpus_index_state"])
    func drainContentQueueOnceLateBusy(table: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let control = LateBusyControl()
        let storage = LateBusyStorage(inner: base, control: control)
        try await migrateStandaloneProfile(storage)
        let source = CorpusDocumentStore(storage: storage)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let record = try await source.put("busy store fixture", id: table, now: now)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        await engine._testInstallLateBusyQueue(QueueKit(backend: PersistenceKitBackend(storage: queueStorage)))
        control.target.withLock { $0 = table }
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)

        var result: Int?
        var failure: String?
        do {
            result = try await engine.drainContentQueueOnce()
        } catch {
            failure = String(describing: error)
        }

        #expect(result == 0)
        #expect(failure == nil)
        let progress = engine.ingestDrainProgress.withLock { $0 }
        #expect(progress.completed > 0)
        #expect(progress.busyFailure == progress.completed)
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 1)
        #expect(depth.inFlight == 0)
        #expect(control.failures.withLock { $0 } == 1)
    }
}
