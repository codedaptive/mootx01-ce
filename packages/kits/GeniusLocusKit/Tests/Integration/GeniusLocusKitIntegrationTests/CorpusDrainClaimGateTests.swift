import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite
struct CorpusDrainClaimGateTests {
    @Test
    func heldForegroundGateStopsBackgroundDrainButNotExplicitDrain() async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let (kit, handle) = try await fixture.provisionGLKEstate()
        let corpus = try #require(await kit.corpusKits[handle])
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        _ = try await kit.capture(handle, fixture.captureFrame("quayside lantern seabirds"),
                                  mode: .regular, now: EncodeDrainNearRealtimeTests.writeInstant)
        try await Task.sleep(for: .seconds(3))
        let depth = try await corpus.ingestQueueDepth()
        try #require(depth.pending == 1)
        #expect(depth.inFlight == 0)
        #expect(try await corpus.bm25TopK(query: "quayside", limit: 10).isEmpty)
        #expect(try await corpus.drainContentQueueOnce() == 1)
        #expect(try await corpus.bm25TopK(query: "quayside", limit: 10).count == 1)
        try await kit.close(handle)
    }
}
