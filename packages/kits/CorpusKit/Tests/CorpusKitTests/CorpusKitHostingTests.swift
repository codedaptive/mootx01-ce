import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("CorpusKit hosting", .scratchDirectory)
struct CorpusKitHostingTests {
    @Test("a run the engine refuses reaches the host as a ModelEngineRefusal of the model")
    func aRunRefusalIsTheHostsRefusal() async throws {
        let encoder = CorpusKitHosting.HostedEncoder(model: "arctic-embed-s-w60", encoder: RefusingEncoder())
        for kind in [HostedTextKind.span, .query] {
            await #expect(throws: ModelEngineRefusal.self) { _ = try await encoder.encode(["a"], as: kind) }
        }
        // Another failure passes through as it is.
        await #expect(throws: EncoderError.loadFailed("x")) {
            _ = try await CorpusKitHosting.refusing("m") { () async throws -> Int in throw EncoderError.loadFailed("x") }
        }
    }

    @Test(arguments: [(String?.none, false), ("reason", true)])
    func hostedIsDeadFollowsTheDeadReason(_ reason: String?, _ dead: Bool) async {
        let encoder = CorpusKitHosting.HostedEncoder(model: "m", encoder: MarkedEncoder(deadReason: reason))
        let scorer = CorpusKitHosting.HostedScorer(model: "m", scorer: MarkedScorer(deadReason: reason))
        #expect(await encoder.isDead() == dead)
        #expect(await scorer.isDead() == dead)
    }
}
