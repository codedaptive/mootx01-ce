// CrossEncoderEffortTests.swift
//
// The recall effort level table: each level's pool / head / spans, `low`
// equal to the packaged profile's limits, the wire spellings, and an
// unknown spelling read as no level.

import Testing
@testable import CorpusKit

@Suite("Cross-encoder effort levels")
struct CrossEncoderEffortTests {

    @Test("each level's taken / scored / spans")
    func table() {
        let rows = CrossEncoderEffort.allCases.map { "\($0.rawValue) \($0.pool) \($0.head) \($0.spans)" }
        #expect(rows == ["low 50 30 3", "medium 100 60 3", "high 150 100 3", "ultra 512 300 3"])
    }

    @Test("low is exactly the packaged MiniLM profile's limits")
    func lowIsTheProfile() {
        let p = CrossEncoderProfile.minilmL6
        #expect((CrossEncoderEffort.low.pool, CrossEncoderEffort.low.head, CrossEncoderEffort.low.spans)
                == (p.pool, p.head, p.spans))
    }

    @Test("the wire spellings read back; anything else is no level")
    func spellings() {
        for level in CrossEncoderEffort.allCases { #expect(CrossEncoderEffort(rawValue: level.rawValue) == level) }
        for text in ["", "LOW", "Low", "max", " low", "extreme"] { #expect(CrossEncoderEffort(rawValue: text) == nil) }
        #expect(CrossEncoderEffort.spelledList == "low, medium, high or ultra")
    }
}
