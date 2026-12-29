import Testing
@testable import CorpusKit

@Suite("CandidateWindow")
struct CandidateWindowTests {
    @Test func candidateWindowSaturatesAtIntMax() {
        #expect(CandidateWindow.initial(limit: 10, floor: 32) == 40)
        #expect(CandidateWindow.initial(limit: 5, floor: 32) == 32)
        #expect(CandidateWindow.initial(limit: 3, floor: 0) == 12)
        #expect(CandidateWindow.initial(limit: 2_305_843_009_213_693_951, floor: 0) == 9_223_372_036_854_775_804)
        #expect(CandidateWindow.initial(limit: 2_305_843_009_213_693_952, floor: 0) == 9_223_372_036_854_775_807)
        #expect(CandidateWindow.initial(limit: Int.max, floor: 32) == 9_223_372_036_854_775_807)
    }

    @Test func candidateWindowDoublingRefusesOverflow() {
        #expect(CandidateWindow.doubled(40) == 80)
        #expect(CandidateWindow.doubled(4_611_686_018_427_387_903) == 9_223_372_036_854_775_806)
        #expect(CandidateWindow.doubled(4_611_686_018_427_387_904) == nil)
        #expect(CandidateWindow.doubled(Int.max) == nil)
    }
}
