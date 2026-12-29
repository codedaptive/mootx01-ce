import Testing
import CorpusKit
@testable import GeniusLocusKit

@Suite struct SpanEncoderLaneCauseTests {
    @Test func causeStrings() {
        #expect(GeniusLocusKit.spanEncoderLaneCause(step: "encode", .deadlineExceeded("x")) == "encode deadline exceeded (x)")
        #expect(GeniusLocusKit.spanEncoderLaneCause(step: "load", .modelDead("m")) == "load model dead (m)")
        #expect(GeniusLocusKit.spanEncoderLaneCause(step: "load", .loadFailed("x")) == "load failed (loadFailed(\"x\"))")
    }
}
