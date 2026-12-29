import CorpusKit
import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite
struct ReindexMissingBarrierDoesNotDrainTests {
    @Test(.timeLimit(.minutes(1)))
    func reindexMissingBarrierDoesNotDrainWhileForegroundGateIsHeld() async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let now = EncodeDrainNearRealtimeTests.writeInstant
        let kit = GeniusLocusKit()
        kit.foregroundGate.enter()
        var held = true
        defer { if held { kit.foregroundGate.leave() } }
        let (_, handle) = try await fixture.provisionGLKEstate(kit: kit)
        let corpus = try #require(await kit.corpusKits[handle])

        for index in 0..<21 {
            _ = try await kit.capture(handle, fixture.captureFrame("baseline entry \(index)"),
                                      mode: .regular, now: now)
        }
        while try await corpus.ingestQueueDepth() != (pending: 0, inFlight: 0) {
            try await corpus.drainContentQueueOnce()
        }
        try #require(try await corpus.count() >= 21)
        let missing = try await kit.capture(handle, fixture.captureFrame("quayside lantern seabirds"), now: now)
        #expect(try await corpus.liveEncodeContentIDs().contains(missing.id) == false)
        #expect(try await corpus.bm25TopK(query: "quayside", limit: 10).isEmpty)
        await kit.setReindexStallWindow(0.2)
        await kit.setReindexDrainWindow(.milliseconds(500))

        await #expect {
            _ = try await kit.reindexMissing(handle: handle, now: now, retrainTail: false,
                                             among: [missing.id], drainWaitBudget: .zero)
        } throws: { error in
            if case CorpusKitError.drainTimeout = error { return true }
            return false
        }
        #expect(try await corpus.ingestQueueDepth().pending == 1)
        #expect(try await corpus.bm25TopK(query: "quayside", limit: 10).isEmpty)

        held = false
        kit.foregroundGate.leave()
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        #expect(try await corpus.bm25TopK(query: "quayside", limit: 10).count == 1)
        try await kit.close(handle)
    }
}
