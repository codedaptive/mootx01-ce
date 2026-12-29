import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Drain settle order")
struct DrainSettleOrderTests {
    @Test func rootRebuildFirstThenSpanSubjectFactThenTheRest() {
        let expected: [DutyKind] = [
            .rootRebuild, .spanEncode, .subjectBackfill, .factExtraction, .chestRebin, .anomalySweep,
            .wingLexicon, .roomTopics, .latticeScore,
        ]
        #expect(DrainSettleOrder.kinds == expected)
    }
}
