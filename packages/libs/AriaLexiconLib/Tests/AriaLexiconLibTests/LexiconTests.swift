// LexiconTests.swift
//
// The grammar contract string; per-type suites cover the vocabulary and relationships.

import Testing
@testable import AriaLexiconLib

@Suite("AriaLexiconLibTests")
struct AriaLexiconLibTests {

    @Test("The grammar sentence is stated exactly")
    func grammarStated() {
        #expect(AriaLexiconLib.grammar == "Every call is one verb applied to a noun, optionally constrained by adjectives.")
    }
}
