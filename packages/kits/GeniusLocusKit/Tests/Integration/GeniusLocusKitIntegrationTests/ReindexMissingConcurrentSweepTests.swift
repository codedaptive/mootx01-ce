import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite
struct ReindexMissingConcurrentSweepTests {
    @Test(arguments: [false, true])
    func tailAndMarkerRunWhenAConcurrentSweepQueuedEveryMissingDrawer(retrainTail: Bool) async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let (kit, handle) = try await fixture.provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        await kit.setReindexStallWindow(0.2)
        let corpus = try #require(await kit.corpusKits[handle])
        try #require(try await corpus.indexedSourceIDs().count <= 20)
        let now = EncodeDrainNearRealtimeTests.writeInstant
        let drawer = try await kit.capture(handle, fixture.captureFrame("concurrent sweep"), now: now)
        let ids: Set<String> = [drawer.id]
        let estate = try await kit.estate(for: handle)
        let before = try await estate.auditEvents(after: nil, limit: 1000)
            .filter { $0.verb == "reindexComplete" }.count
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        await kit.setReindexPassStartHookForTests {
            let queued = try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: now)
            #expect(queued == MissingDrawersReport(enqueued: 1, missing: 1))
        }
        let n = try await kit.reindexMissing(handle: handle, now: now, retrainTail: retrainTail,
                                             among: ids, drainWaitBudget: .seconds(1))
        #expect(n == 0)
        let markers = try await estate.auditEvents(after: nil, limit: 1000)
            .filter { $0.verb == "reindexComplete" }
        #expect(markers.count == before + 1)
        if markers.count > before {
            #expect(markers.last?.reason?.hasSuffix(" rows=0") == true)
        }
    }
}
