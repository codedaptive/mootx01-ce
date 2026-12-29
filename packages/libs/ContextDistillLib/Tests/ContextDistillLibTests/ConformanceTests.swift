// ConformanceTests.swift
// Oracle-vector conformance tests for ContextDistillLib.
//
// Shape conformance over the four v22 beds is in
// Tests/Validation/ContextDistillLibValidationTests/ConformanceValidationTests.swift.
//
// The debug7 full-row conformance test compares every expected-output field
// in the oracle row against ContextDistiller.distill(_:converter:boundedSelection:) output.
// Excluded fields: drawer_id, event_time, original, candidate, enrichment_trailer.

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Full-row conformance (v23.2 — 7 debug7 rows)

/// Full-row conformance for the v23.2 attributed converter over all 7 debug7 rows.
@Test("Full-row conformance — v23.2 attributed debug7 (7 rows)")
func fullRowConformance_v23Attributed_debug7() throws {
    let distiller = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    let rows = loadOracleRows(
        bed: "debug7",
        converterSuffix: "intent-span-v23-attributed"
    )
    for row in rows {
        try assertFullRowMatch(
            row,
            distiller: distiller,
            converter: .intentSpanV23Attributed
        )
    }
}

// MARK: - Smoke tests for supporting types

@Test("ContextDistillConverter identifiers")
func contextDistillConverterIdentifiers() {
    let c = ContextDistillConverter.completeFormV6
    #expect(c.id             == "complete-form@complete-form-visible-v6")
    #expect(ContextDistillConverter(rawValue: "intentSpanV22") == nil)
    #expect(!ContextDistillConverter.allCases.contains {
        $0.id == "intent-span@intent-span-v22-authority-closure"
    })
    #expect(c.converterVersion == "distill-plus-v1")
    #expect(c.schemaVersion  == 1)

    let attributed = ContextDistillConverter.intentSpanV23Attributed
    #expect(attributed.id
        == "intent-span-v23-attributed@intent-span-v23.2-attributed-prose")
    #expect(attributed.converterVersion == "distill-plus-v1")
    #expect(attributed.schemaVersion == 1)
}

@Test("v23.2 peer dialogue is explicit and keeps the frozen v22 detail identity")
func v23AttributedPeerDialogueIsExplicit() {
    let source = [
        "Alice: Good morning!",
        "Bob: Hello there!",
        "Alice: I prefer the blue design.",
        "Bob: We agreed to ship it Friday.",
        "Alice: Do not change the quantity of 12.",
        "Bob: The Boston launch remains approved.",
    ].joined(separator: "\n")
    let input = DistillationInput(original: source)
    let distiller = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))

    let attributed = distiller.distill(input, converter: .intentSpanV23Attributed)
    #expect(attributed.selectionDetails["mode"] as? String == "peer-dialogue")
    #expect(attributed.selectionDetails["intent_span_version"] as? String
        == "intent-span-v22-authority-closure")
    #expect(attributed.selectionDetails["rendering"] as? String
        == "inline-attributed-prose")
    #expect(attributed.compactCore == [
        "Alice said: “I prefer the blue design.”",
        "Bob said: “We agreed to ship it Friday.”",
        "Alice said: “Do not change the quantity of 12.”",
        "Bob said: “The Boston launch remains approved.”",
    ].joined(separator: " "))
}

@Test(
    "v23.2 peer topology rejects metadata, weak coverage, and weak switching",
    arguments: [
        [
            "Name: Alice", "Date: 2026-09-01", "Name: Bob",
            "Date: 2026-09-02", "Name: Carol", "Date: 2026-09-03",
        ].joined(separator: "\n"),
        [
            "Alice: one", "Bob: two", "Alice: three", "Bob: four",
            "Alice: five", "Bob: six", "an unlabeled seventh line",
        ].joined(separator: "\n"),
        [
            "Alice: one", "Alice: two", "Alice: three",
            "Bob: four", "Bob: five", "Bob: six",
        ].joined(separator: "\n"),
    ]
)

func v23AttributedPeerTopologyRejectsFalsePositives(_ source: String) {
    let result = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)).distill(
        DistillationInput(original: source),
        converter: .intentSpanV23Attributed
    )
    #expect(result.selectionDetails["mode"] as? String != "peer-dialogue")
    #expect(result.selectionDetails["rendering"] as? String == "source-exact")
}

@Test("DistillationInput initialisation")
func distillationInputInit() {
    let di = DistillationInput(original: "hello", enrichmentTrailer: "(*[ ]*)")
    #expect(di.original == "hello")
    #expect(di.enrichmentTrailer == "(*[ ]*)")

    let di2 = DistillationInput(original: "world")
    #expect(di2.enrichmentTrailer == "")
}

@Test("ShapeDecision has(_:) and asDict() keys")
func shapeDecisionAccessors() throws {
    let sd = ShapeDecision(
        primary: "dialogue",
        labels: ["dialogue"],
        scores: ["dialogue": 11, "timeline": 0, "outline": 0, "entity_dense": 0, "prose": 0],
        features: ["chars": 100, "lines": 5, "tag_lines": 3, "distinct_tags": 2,
                   "known_speaker_lines": 2, "tag_line_pct": 60, "top2_tag_pct": 100,
                   "tag_switch_pct": 100, "date_lead_lines": 0, "date_lead_pct": 0,
                   "bullet_lines": 0, "bullet_line_pct": 0, "heading_lines": 0,
                   "pipe_parts": 1, "pipe_date_parts": 0, "date_mentions": 0,
                   "number_mentions": 0, "email_mentions": 0, "average_line_chars": 20],
        confidenceMargin: 11
    )
    #expect(sd.has("dialogue"))
    #expect(!sd.has("timeline"))

    let d = sd.asDict()
    #expect(d["primary"] as? String == "dialogue")
    #expect(d["confidence_margin"] as? Int == 11)
    let labels = d["labels"] as? [String]
    #expect(labels == ["dialogue"])

    // canonicalJSON must not throw and must contain all five top-level keys
    let json = try sd.canonicalJSON()
    #expect(json.contains("\"primary\""))
    #expect(json.contains("\"labels\""))
    #expect(json.contains("\"scores\""))
    #expect(json.contains("\"features\""))
    #expect(json.contains("\"confidence_margin\""))
}

@Test("combine(_:trailer:) mirrors _combine")
func combineHelper() {
    #expect(combine("core", trailer: "(*[ e: v ]*)")  == "core (*[ e: v ]*)")
    #expect(combine("core", trailer: "")              == "core")
    #expect(combine("",     trailer: "(*[ e: v ]*)") == "(*[ e: v ]*)")
    #expect(combine("",     trailer: "")             == "")
}

@Test("ContextDistiller assembles identity fields correctly")
func contextDistillerIdentityFields() {
    let distiller = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    let input = DistillationInput(original: "Hello world.", enrichmentTrailer: "")
    let result = distiller.distill(input, converter: .completeFormV6)

    #expect(result.schemaVersion     == 1)
    #expect(result.converterVersion  == "distill-plus-v1")
    #expect(result.rulesetVersion    == "complete-form-visible-v6")
    #expect(result.converterID       == "complete-form@complete-form-visible-v6")
    #expect(result.sourceSHA256      == sourceDigest("Hello world."))
    #expect(result.spanOffsetUnit    == "unicode-code-point")
    #expect(result.spanUTF8OffsetUnit == "byte")
}
