import Testing
import CorpusKit
@testable import GeniusLocusKit

@Suite struct DeadSpanEncoderLaneTests {
    @Test func preservesSpecAndRefusesEveryEncoding() async {
        let lane = DeadSpanEncoderLane(spec: .floor, cause: "stuck prediction")
        #expect(lane.spec == .floor)
        #expect(await lane.computePlacement() == nil)
        await lane.reattemptEngine()
        await #expect(throws: EncoderError.modelDead("stuck prediction")) {
            try await lane.encodeQuery("query")
        }
        await #expect(throws: EncoderError.modelDead("stuck prediction")) {
            try await lane.encodeSpans(["first", "second"])
        }
        await #expect(throws: EncoderError.modelDead("stuck prediction")) {
            try await lane.encodeQuery("again")
        }
    }
}
