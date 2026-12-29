import Testing
import CorpusKit
@testable import GeniusLocusKit

@Suite struct RequireAttachedWholeContentTests {
    @Test func standaloneIsRefused() {
        #expect(throws: GeniusLocusKitError.corpusModeViolation(mode: .standalone, indexUnit: .wholeContent)) {
            try requireAttachedWholeContent(mode: .standalone, indexUnit: .wholeContent)
        }
    }

    @Test func attachedWholeContentPasses() throws {
        try requireAttachedWholeContent(mode: .attached, indexUnit: .wholeContent)
    }
}
