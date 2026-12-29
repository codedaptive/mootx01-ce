import QueueKit
import Testing
@testable import CorpusKit

#if DEBUG
extension BM25RebuildDutyIntegrationTests {
    @Test(.timeLimit(.minutes(1)))
    func busyAsideReleasesDutyJob() async throws {
        let (storage, store, _, queue, gate, duty) = try await fixture(drop: true)
        while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
        let asideGate = RebuildDutyGate(open: true)
        await asideGate.holdBuild()
        await store.setAsideBuildHold { await asideGate.hold() }
        let aside = Task { try await store.buildAside { await asideGate.mayClaim() } }
        await asideGate.waitForHold()
        #expect(try await store.runRebuildDuty { true } == .busy)
        duty.start()
        await gate.waitForAsk(3)
        await gate.releaseBuild(continueBuild: false)
        while true {
            let pending = try await queue.pendingCount(stream: bm25RebuildStream)
            let inFlight = try await queue.inFlightCount(stream: bm25RebuildStream)
            if pending == 1 && inFlight == 0 { break }
            await Task.yield()
        }
        #expect(try await queue.completed(streamID: bm25RebuildStream).isEmpty)
        await duty.stop()
        await asideGate.releaseBuild(continueBuild: false)
        _ = try await aside.value
        await storage.close()
    }
}
#endif
