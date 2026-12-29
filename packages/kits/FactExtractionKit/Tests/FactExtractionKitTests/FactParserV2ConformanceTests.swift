import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

/// Contract 2.0.0 C5 v2, the fixed no-model parser check: each case of
/// `Tests/Conformance/fact_parser_v2.json` is one finder-list entry run through
/// `SelectedTinyFactExtractor` with a stub selector and a stub generator, and
/// each stored candidate (v4 fields, evidence quote, projected triple) and the
/// refusal reasons must match the file. Swift is
/// ground truth: with `FACT_PARSER_V2_WRITE=1` this suite writes its results
/// into the file instead of comparing (see `fact_parser_v2.py`). The Rust twin
/// is `rust-providers/tests/fact_parser_v2_conformance.rs`.
@Suite struct FactParserV2ConformanceTests {
    struct Case { let name: String; let template: String; let text: String; let raw: String; let accepted: [[String: Any]]; let reasons: [String] }

    static let path = TemplateProjectionConformanceTests.conformance.appendingPathComponent("fact_parser_v2.json")

    /// One span holding the whole text, routed to `template` alone.
    struct OneEntry: FactSpanListSelector {
        let template: String
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] { [.init(template: template, confidence: 1)] }
    }

    /// The case's stored candidates and reasons, as the product computes them. A candidate is its payload
    /// `fields`, its `evidence` quote and its `subject` / `predicate` / `object`.
    static func run(_ item: Case, library: FactTemplateLibrary) async throws -> (accepted: [[String: Any]], reasons: [String]) {
        let raw = item.raw
        let extractor = SelectedTinyFactExtractor(spec: .init(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
            extractorKind: .specializedModel, maximumInputCharacters: 100_000, maximumFactsPerSource: 64),
            library: library, selector: OneEntry(template: item.template)) { _, _ in raw }
        let text = item.text
        let result = try await extractor.extractShaped(.init(request: .init(sourceID: "s", sourceDigest: "d", sourceText: text,
            eligibleSourceSpans: [.init(start: 0, end: text.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: text.utf8.count)],
            maximumFacts: 64), sourceRevision: .init(estateID: "e", sourceID: "s", contentDigest: "d", contextRevision: ""),
            shapeIDs: [], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 64)))
        return (result.canonicalCandidates.map { item -> [String: Any] in
            ["fields": item.canonicalValue.templatePayload!.fields, "evidence": item.candidate.evidenceQuote,
             "subject": item.candidate.subject, "predicate": item.candidate.predicate, "object": item.candidate.object]
        }, result.rejectedReasons)
    }

    /// Control characters, bidi controls and joiners glue text; they do not separate words. A value whose match
    /// touches one does not ground, and an evidence interval holding a control or bidi control is refused, so the
    /// adversarial texts (cases 8, 9 and 10) store nothing. A joiner inside an emoji between two
    /// words changes nothing. The Rust twin is `controls_and_joiners_do_not_separate_words`, on the same strings.
    @Test("Controls, bidi controls and joiners do not separate words")
    func controlsAndJoinersDoNotSeparateWords() async throws {
        let data = try Data(contentsOf: Self.path)
        let document = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent(try #require(document["templates_directory"] as? String)), digest: "fact-parser-v2")
        func run(_ text: String, _ subject: String, _ value: String) async throws -> (accepted: [[String: Any]], reasons: [String]) {
            let raw = String(decoding: try JSONSerialization.data(withJSONObject:
                ["characteristic": [["Subject": subject, "Value": value, "Qualifier": ""]]]), as: UTF8.self)
            return try await Self.run(Case(name: "", template: "characteristic", text: text, raw: raw, accepted: [], reasons: []),
                                      library: library)
        }
        #expect(try await run("status\u{0} code bell red", "status", "code").reasons == ["characteristic:ungrounded"])
        #expect(try await run("\u{202E}abc\u{202C} is \u{2067}\u{645}\u{631}\u{62D}\u{628}\u{627}\u{2069}", "abc",
                              "\u{645}\u{631}\u{62D}\u{628}\u{627}").reasons == ["characteristic:ungrounded"])
        #expect(try await run("family\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}gathering today", "family", "gathering").reasons
                == ["characteristic:ungrounded"])
        // A value that carries the joiner itself does not ground either.
        #expect(try await run("family\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}gathering today", "family", "\u{200D}gathering").reasons
                == ["characteristic:ungrounded"])
        #expect(try await run("family\u{200D}\u{1F468} gathering today", "family\u{200D}", "gathering").reasons
                == ["characteristic:ungrounded"])
        #expect(try await run("bell \u{1B}[31m red end", "bell", "red").reasons == ["characteristic:control_in_evidence"])
        let kept = try await run("my family \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} gathering today", "family", "gathering")
        #expect(kept.reasons == [])
        #expect(kept.accepted.first?["evidence"] as? String == "family \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} gathering")
    }

    /// Ranges are source scalar offsets after whitespace collapse and lower-casing. The Rust twin is
    /// `evidence_quotes_the_whole_word_occurrence`.
    @Test("Grounding ranges are source scalar offsets of the first whole-word occurrence")
    func groundingRangesAreSourceScalarOffsets() {
        let grounding = GroundingText("  Zoë   ÉCRIT\tà São  Paulo ")
        #expect(grounding.wholeWordRange(of: "zoë écrit") == 2..<13)
        #expect(grounding.wholeWordRange(of: "são paulo") == 16..<26)
        #expect(grounding.wholeWordRange(of: "Sã") == nil)
        #expect(grounding.wholeWordRange(of: "  ") == nil)
    }

    @Test("Every parser case stores the expected v4 fields and refuses with the expected reasons")
    func everyCaseMatchesTheVector() async throws {
        let data = try Data(contentsOf: Self.path)
        var document = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent(try #require(document["templates_directory"] as? String)), digest: "fact-parser-v2")
        var rows = try #require(document["cases"] as? [[String: Any]])
        let write = ProcessInfo.processInfo.environment["FACT_PARSER_V2_WRITE"] == "1"
        var refusals: [String: Int] = [:]
        for index in rows.indices {
            let row = rows[index]
            let item = Case(name: row["name"] as! String, template: row["template"] as! String, text: row["text"] as! String,
                            raw: row["raw"] as! String, accepted: row["accepted"] as! [[String: Any]], reasons: row["reasons"] as! [String])
            let result = try await Self.run(item, library: library)
            for reason in result.reasons { refusals[String(reason.split(separator: ":").last!), default: 0] += 1 }
            if write {
                rows[index]["accepted"] = result.accepted
                rows[index]["reasons"] = result.reasons
            } else {
                #expect((result.accepted as NSArray).isEqual(item.accepted as NSArray), "\(item.name)")
                #expect(result.reasons == item.reasons, "\(item.name)")
            }
        }
        // Rows refused per reason over the whole vector, for the completion report.
        print("fact_parser_v2 refusals:", refusals.sorted { $0.key < $1.key }.map { "\($0.key)=\($0.value)" }.joined(separator: " "))
        if write {
            document["cases"] = rows
            let out = try JSONSerialization.data(withJSONObject: document, options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes])
            try (out + Data("\n".utf8)).write(to: Self.path)
        } else {
            // Each reason the parser can reach from model output occurs in the vector, so each rule is pinned in
            // both ports. `invalid_projection` is the storage guard behind the other checks; no raw output in
            // the vector reaches it, and it is pinned by the template projection vector instead.
            let pinned: Set<String> = ["wrong_fields", "ungrounded", "missing_required", "field_too_long", "evidence_too_wide",
                                       "invalid_birthday_precision", "incomplete_output", "wrong_key"]
            #expect(pinned.isSubset(of: refusals.keys), "\(refusals)")
        }
    }
}
