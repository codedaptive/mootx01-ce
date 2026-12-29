import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite
struct EnqueueMissingDrawersHeldGateTests {
    @Test(.timeLimit(.minutes(1)))
    func enqueueReturnsWithDrawerOnLiveFrontierWhileForegroundGateIsHeld() async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let (kit, handle) = try await fixture.provisionGLKEstate()
        let corpus = try #require(await kit.corpusKits[handle])
        let now = EncodeDrainNearRealtimeTests.writeInstant
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        let missing = try await kit.capture(handle, fixture.captureFrame("quayside lantern seabirds"), now: now)
        #expect(try await corpus.liveEncodeContentIDs().contains(missing.id) == false)

        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        let report = try await kit.enqueueMissingDrawers(handle: handle, among: [missing.id], now: now)
        #expect(report == MissingDrawersReport(enqueued: 1, missing: 1))
        #expect(try await corpus.liveEncodeContentIDs().contains(missing.id))
        try await kit.close(handle)
    }
}
