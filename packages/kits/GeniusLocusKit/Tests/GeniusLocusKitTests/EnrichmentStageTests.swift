// EnrichmentStageTests.swift
//
// Pipeline-p2 categorizer pins (schema 19).
// `trailer(forContent:)` stays for ContextDistillLib (inline distillation).
// `facts(forContent:)` is the new schema-19 API that writes `ssc_facts`.
// The HMM path is deterministic (word-class baseline + bundled FDC canon),
// so these literals are CROSS-PORT golden pins — the Rust twin asserts
// the same strings in brain/enrichment_stage/enrichment_stage_tests.rs.

import Testing
import EideticLib
import LatticeLib
import CorpusKit
@testable import GeniusLocusKit

struct EnrichmentStageTests {

    @Test("no anchoring noun → empty trailer and nil facts")
    func emptyWhenNothingAnchors() {
        #expect(EnrichmentStage.trailer(forContent: "") == "")
        #expect(EnrichmentStage.trailer(forContent: "ok so um yeah") == "")
        #expect(EnrichmentStage.facts(forContent: "") == nil)
        #expect(EnrichmentStage.facts(forContent: "ok so um yeah") == nil)
    }

    @Test("trailer is grammar-v1 shaped with (*[ … ]*) delimiters")
    func trailerShape() throws {
        let t = EnrichmentStage.trailer(
            forContent: "I finally finished my first full screenplay and printed it last Friday.")
        try #require(!t.isEmpty, "the screenplay fixture must anchor a noun")
        #expect(t.hasPrefix(" (*[ "))
        #expect(t.hasSuffix(" ]*)"))
        // Determinism: same input, same output.
        #expect(t == EnrichmentStage.trailer(
            forContent: "I finally finished my first full screenplay and printed it last Friday."))
    }

    @Test("facts(forContent:) returns bare pair list — no delimiters")
    func factsNoBareDelimiters() throws {
        let f = try #require(EnrichmentStage.facts(forContent: "We visited the Louvre in Paris last Tuesday."))
        // No grammar-v1 delimiters in the bare pair list.
        #expect(!f.contains("(*["))
        #expect(!f.contains("]*)"))
        #expect(f.contains(":"), "the fixture must produce at least one pair")
    }

    @Test("evaluative adjectives do not appear in facts — stop list applied")
    func evaluativeAdjectivesBlocked() throws {
        // Failure mode: stop list missing "good" → "entity: good" appears.
        let f = try #require(EnrichmentStage.facts(
            forContent: "We met Sarah at the Louvre on Tuesday, it was good"))
        try #require(!f.isEmpty, "the named-entity fixture must produce facts")
        #expect(!f.contains("entity: good"), "evaluative adjective leaked into facts")
    }

    @Test("function words never become facts")
    func stopwordsNeverAnchor() {
        let t = EnrichmentStage.trailer(
            forContent: "The idea is that they have been with you and them about it.")
        #expect(!t.contains("entity: the"))
        #expect(!t.contains("entity: they"))
    }

    @Test("multi-word entities anchor as phrases with country facts")
    func multiWordAnchoring() {
        let t = EnrichmentStage.trailer(
            forContent: "We got back from an awesome trip to Rio de Janeiro yesterday.")
        #expect(t.contains("entity: rio de janeiro"))
        #expect(t.contains("country: brazil"))
        // The fragments never re-anchor separately.
        #expect(!t.contains("entity: rio,") && !t.contains("entity: janeiro"))
    }

    @Test("facts are capped and deduplicated")
    func capAndDedup() throws {
        let long = Array(repeating: "painting music travel robot guitar camera festival", count: 5)
            .joined(separator: " ")
        let t = EnrichmentStage.trailer(forContent: long)
        try #require(!t.isEmpty, "the repeated noun fixture must anchor")
        let pairs = t.dropFirst(" (*[ ".count).dropLast(" ]*)".count).split(separator: ",")
        #expect(!pairs.isEmpty)
        #expect(pairs.count <= EnrichmentStage.maxFacts)
        #expect(Set(pairs.map { $0.trimmingCharacters(in: .whitespaces) }).count == pairs.count)
    }
}

/// Query-side lattice anchoring (W2.5 Track S) — same selection rules as the
/// categorizer, one anchor per query.
@Suite("QueryLatticeAnchor")
struct QueryLatticeAnchorTests {


    @Test("first anchoring noun wins and matches EideticLib's anchor")
    func nounAnchors() {
        // Selection-logic pin without pinning HMM word classes: compute the
        // first token that satisfies the categorizer's own predicate chain,
        // then assert derive() picked exactly that token's anchor.
        let text = "tell me about the painting guitar camera"
        let tokens = text.split(whereSeparator: { !$0.isLetter }).map { $0.lowercased() }
        let expected = tokens.lazy
            .filter { $0.count >= 3 && !EnrichmentStage.stopwords.contains($0) }
            .filter { LatticeLib.wordClass($0) == .noun }
            .map { EideticLib.lookup($0) }
            .first { !$0.code.isEmpty && $0.code != "000" }
        let a = QueryLatticeAnchor.derive(from: text)
        if let expected {
            #expect(a.udcCode == expected.code)
            #expect(a.qid == (expected.wikidataQID ?? ""))
        } else {
            #expect(a.udcCode == "" && a.qid == "")
        }
        // The fixture is chosen so at least one noun anchors — if the canon
        // ever stops anchoring all three, this pin must be re-fixtured.
        #expect(expected != nil)
    }

    @Test("stopword-only or unanchorable text yields the empty anchor")
    func unanchorable() {
        let a = QueryLatticeAnchor.derive(from: "the and was were yeah okay")
        #expect(a.udcCode == "" && a.qid == "")
    }

    // Golden pin (cross-port conformance vector), mirrored in enrichment_stage/enrichment_stage_tests.rs
    // (#[test] query_anchor_golden_pin_m4). Same input/output asserted in both ports.
    @Test("Golden pin: phrase-anchored query → Q8678")
    func m4GoldenPin() {
        let a = QueryLatticeAnchor.derive(from: "Where is Rio de Janeiro?")
        // Multi-word phrase "rio de janeiro" matches QIDFacts → QID Q8678, no FDC code.
        // This is the canonical cross-port conformance vector for the anchor path.
        #expect(a.qid == "Q8678")
        #expect(a.udcCode == "")
    }
}
