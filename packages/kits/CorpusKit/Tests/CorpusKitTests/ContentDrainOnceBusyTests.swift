import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import Testing
@testable import CorpusKit

@Suite("Content drain once: busy and non-busy errors")
struct ContentDrainOnceBusyTests {
    @Test(arguments: [true, false])
    func drainContentQueueOnce(busyClaim: Bool) async throws {
        let fixture = try await ContentDrainBusyStoreTests.BusyFixture.make()
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let flags = CrashRecoveryReclaimTests.BarrierScriptFlags()
        let backend = CrashRecoveryReclaimTests.BarrierScriptedBackend(
            inner: PersistenceKitBackend(storage: queueStorage), flags: flags
        ) { _, real in
            try await real.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
        }
        try await fixture.engine._testInstallBarrierCommitQueue(QueueKit(backend: backend))
        try await fixture.enqueueUpsert()
        if busyClaim {
            #expect(try await fixture.engine.drainContentQueueOnce() >= 1)
            #expect(fixture.engine.ingestDrainProgress.withLock { $0.completed } > 0)
            try await fixture.enqueueUpsert(at: 1)
        }
        flags.failClaim.withLock { $0 = busyClaim }
        flags.failReply.withLock { $0 = !busyClaim }

        var result: Int?
        var failure: String?
        do {
            result = try await fixture.engine.drainContentQueueOnce()
        } catch {
            failure = String(describing: error)
        }

        if busyClaim {
            #expect(result == 0)
            #expect(failure == nil)
            let progress = fixture.engine.ingestDrainProgress.withLock { $0 }
            #expect(progress.completed > 0)
            #expect(progress.busyFailure == progress.completed)
        } else {
            #expect(failure?.contains("synthetic terminal reply failure") == true)
        }
    }
}
