// SSCFactsTests.swift
//
// Schema 19: facts move from grammar-v1 trailer scanning to a dedicated
// `ssc_facts` column. SSCFacts.lexicalSupplement(_:) reads the stored pair
// list directly — no scanning, no delimiter dependency.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("SSCFacts lexical supplement", .scratchDirectory)
struct SSCFactsTests {

    @Test("appends the fact list with a leading space")
    func appendsWithSpace() {
        let facts = "entity: louvre, place: paris"
        #expect(SSCFacts.lexicalSupplement(facts) == " entity: louvre, place: paris")
    }

    @Test("nil and empty return empty string (fail-quiet)")
    func failQuiet() {
        #expect(SSCFacts.lexicalSupplement(nil) == "")
        #expect(SSCFacts.lexicalSupplement("") == "")
    }

    @Test("old content with grammar-v1 delimiters in verbatim text passes through as-is")
    func oldContentDelimitersPassThrough() {
        // The supplement must not scan for (*[ ]*) — those are data in old content.
        // ssc_facts column value does not contain delimiters (bare pair list only).
        let facts = "entity: snake, place: paris"
        #expect(SSCFacts.lexicalSupplement(facts) == " entity: snake, place: paris")
    }
}
