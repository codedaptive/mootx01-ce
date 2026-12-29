import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct SpanEncoderLaneDeadCauseTests {
    @Test func deadCauseIsNilLiveAndCauseWhenOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "dead")
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "dead")
    }

}
