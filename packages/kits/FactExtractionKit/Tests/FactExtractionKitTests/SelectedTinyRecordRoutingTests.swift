import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders

/// The selected-Tiny extractor over a record-level, multi-pass selector
/// (contract C16 v3): the prefetch runs each pass over every record before
/// the next, and Tiny reads each routed entry's own span. The Rust twins are
/// in `rust-providers/src/selected_tiny_fact_extractor.rs`.
@Suite struct SelectedTinyRecordRoutingTests {
    static func library() throws -> FactTemplateLibrary {
        let objects = [
            #"{"schema_version":2,"template":"birthday","parent":"Demographics","shape":"factoid","bit":2,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{"relative":{"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"]}},"slot_map":{"subject":["subject"],"value":["date_as_written"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"birthday_on","object":"value"}]}}"#,
            #"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#
        ]
        return try FactTemplateLibrary(definitions:objects.map {try JSONDecoder().decode(FactTemplateDefinition.self,from:Data($0.utf8))},digest:"test-library")
    }
    static func request(_ text: String) -> ShapedFactRequest {
        .init(request: .init(sourceID: "source", sourceDigest: "digest", sourceText: text,
                             eligibleSourceSpans: [.init(start: 0, end: text.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: text.utf8.count)],
                             maximumFacts: 8),
              sourceRevision: .init(estateID: "estate", sourceID: "source", contentDigest: "digest", contextRevision: ""),
              shapeIDs: [], sourceContext: #"{"conversation_date":"2026-09-26","speaker":"user"}"#,
              workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 8))
    }
    static let spec = FactExtractorModelSpec(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
        extractorKind: .specializedModel, maximumInputCharacters: 10000, maximumFactsPerSource: 8)

    actor Log { var calls: [String] = []; func add(_ call: String) { calls.append(call) } }

    /// Two passes; `cut` gives the scalar index the split cuts at (before
    /// "Jane is" by default). Each pass logs the first four characters of the
    /// record's first span, and the route sends one occupation entry on the
    /// second span.
    struct TwoPassSelector: FactTemplateSelector {
        let log: Log
        var cut: @Sendable (String) -> Int = { text in
            text.unicodeScalars.distance(from: text.unicodeScalars.startIndex, to: text.range(of: "Jane is")!.lowerBound)
        }
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            let scalars = Array(text.unicodeScalars), index = cut(text)
            return [.init(text: String(String.UnicodeScalarView(scalars[0..<index])), startScalar: 0, endScalar: index),
                    .init(text: String(String.UnicodeScalarView(scalars[index...])), startScalar: index, endScalar: scalars.count)]
        }
        var findPasses: Int { 2 }
        func findPass(_ pass: Int, spans: [String]) async throws -> FactSelectorPass {
            await log.add("pass\(pass):\(spans[0].prefix(4))")
            return .probabilities(spans.map { _ in ["occupation": Double(pass)] })
        }
        func route(spans: [String], passes: [FactSelectorPass]) throws -> [FactRoutedFinding] {
            guard passes.count == 2 else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
            return [FactRoutedFinding(span: 1, finding: .init(template: "occupation", confidence: 0.75))]
        }
    }

    @Test("a prefetch runs each pass over every record before the next pass, then Tiny on each entry's own span")
    func aPrefetchRunsEachPassOverEveryRecordAndTinyReadsTheEntrysSpan() async throws {
        let log = Log()
        let extractor = SelectedTinyFactExtractor(spec: Self.spec, library: try Self.library(), selector: TwoPassSelector(log: log)) { prompt, _ in
            let employer = prompt.contains("Acme") ? "Acme" : "Bolt"
            await log.add("generate:" + employer)
            return #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":""# + employer + #""}]}"#
        }
        let first = Self.request("Jane's birthday is next week. Jane is an engineer at Acme.")
        let second = Self.request("Mia's birthday is today. Jane is an engineer at Bolt.")
        await extractor.prefetch([first, second])
        let prefetched = await log.calls
        #expect(prefetched == ["pass0:Jane", "pass0:Mia'", "pass1:Jane", "pass1:Mia'", "generate:Acme", "generate:Bolt"])
        let result = try await extractor.extractShaped(first)
        #expect(await log.calls == prefetched, "the extraction reads the prefetch and calls no model")
        // The prompt is the entry's span alone, and the row id names it.
        #expect(result.canonicalCandidates.map(\.candidate.object) == ["Acme"])
        #expect(result.canonicalCandidates.first?.canonicalValue.templatePayload?.sourceRowID == "source#1")
        #expect(result.canonicalCandidates.first?.canonicalValue.templatePayload?.finderConfidence == 0.75)
        await extractor.endPrefetch()
    }

    @Test("records whose spans join to the same text keep their own passes")
    func recordsWhoseSpansJoinAlikeKeepTheirOwnPasses() async throws {
        // ["a\0b", "c"] and ["a", "b\0c"] would share a key if the spans were joined with NUL.
        let log = Log()
        let extractor = SelectedTinyFactExtractor(spec: Self.spec, library: try Self.library(),
            selector: TwoPassSelector(log: log, cut: { $0.contains("\u{0}b") ? 3 : 1 })) { _, _ in #"{"occupation":[]}"# }
        await extractor.prefetch([Self.request("a\u{0}bc"), Self.request("ab\u{0}c")])
        #expect(await log.calls.filter { $0.hasPrefix("pass0") }.count == 2)
        await extractor.endPrefetch()
    }
}
