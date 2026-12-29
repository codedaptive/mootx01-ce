// TokenCompaction+EstimateTokenCountTests.swift
//
// Unit tests of `TokenCompaction.estimateTokenCount` (TokenCompaction+EstimateTokenCount.swift).

import Testing
@testable import SubstrateML

extension TokenCountEstimateTests {
    @Test("empty text estimates zero")
    func emptyIsZero() {
        #expect(TokenCompaction.estimateTokenCount("") == 0)
    }

    @Test("fixed-point formula on known inputs")
    func knownValues() {
        // "Favorite color blue." — 20 UTF-8 bytes, 3 words:
        // (3*20 + 16*3 + 12) / 24 = 120/24 = 5
        #expect(TokenCompaction.estimateTokenCount("Favorite color blue.") == 5)
        // "hi" — 2 bytes, 1 word: (6 + 16 + 12)/24 = 34/24 = 1
        #expect(TokenCompaction.estimateTokenCount("hi") == 1)
    }

    @Test("estimate grows monotonically with prose length")
    func monotoneGrowth() {
        let short = TokenCompaction.estimateTokenCount("Quarterly planning meeting moved.")
        let long = TokenCompaction.estimateTokenCount(
            "Quarterly planning meeting moved Tuesday March 3 to Thursday March 5; "
            + "4th floor conference room under renovation.")
        #expect(long > short)
        #expect(short >= 1)
    }

    @Test("non-ASCII text counts UTF-8 bytes, not characters")
    func utf8Bytes() {
        // "café" = 5 UTF-8 bytes, 1 word: (15 + 16 + 12)/24 = 43/24 = 1
        #expect(TokenCompaction.estimateTokenCount("café") == 1)
    }
}
