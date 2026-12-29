import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

@Suite("Native literal value recipes")
struct NativeFactValueRecipeTests {
    @Test("both adapters publish source-validated values and preserve unresolved scope")
    func sharedNativeValuesAndLoCoMo() async throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/native_fact_values_v2.json")
        let fixtureData = try Data(contentsOf: url)
        let decoded = try JSONSerialization.jsonObject(with: fixtureData)
        let fixture = try #require(decoded as? [String: Any])
        let cases = try #require(fixture["cases"] as? [[String: Any]])
        #expect(cases.count == 49)
        for row in cases {
            let id = try #require(row["id"] as? String), source = try #require(row["source"] as? String)
            let shape = try #require(row["shape"] as? String)
            let output = try #require(row["output"] as? [String: Any])
            let raw = String(decoding: try JSONSerialization.data(withJSONObject: output, options: [.sortedKeys]), as: UTF8.self)
            let expected = try #require(row["expected"] as? [[String: String]])
            let allCandidatesValid = try #require(row["complete"] as? Bool)
            let request = ShapedFactRequest(request: .init(sourceID: id, sourceDigest: "fixture-digest", sourceText: source,
                eligibleSourceSpans: [.init(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)], maximumFacts: 8),
                sourceRevision: .init(estateID: "fixture", sourceID: id, contentDigest: "fixture-digest", contextRevision: "1"),
                shapeIDs: [shape], attribution: row["attribution"] as? String, sourceContext: row["context"] as? String,
                workBudget: .init(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 8))
            let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "native-values", modelVersion: "2",
                schemaVersion: "typed-kgfacts-v1", extractorKind: .specializedModel,
                maximumInputCharacters: 20000, maximumFactsPerSource: 8)
            let adapters: [any ShapedFactExtractor] = [TinyFactTemplateAdapter(spec: spec) { _, _ in raw }]
            for adapter in adapters {
                if row["throws"] as? Bool == true {
                    await #expect(throws: FactExtractionError.self) { try await adapter.extractShaped(request) }
                    continue
                }
                let result = try await adapter.extractShaped(request)
                let grounded = FactGroundingValidator.validate(response: result.response, request: request.request,
                    originalSource: source, expectedSpec: spec)
                #expect(grounded.accepted.count == expected.count, "\(id)")
                for fact in grounded.accepted {
                    let bytes = Array(source.utf8)
                    #expect(String(decoding: bytes[fact.evidenceSpan.startUTF8Byte..<fact.evidenceSpan.endUTF8Byte], as: UTF8.self) == fact.evidenceQuote, "\(id)")
                }
                #expect(result.canonicalCandidates.count == expected.count, "\(id): \(result.rejectedReasons)")
                #expect(result.coverage.complete, "\(id)")
                if !allCandidatesValid { #expect(!result.rejectedReasons.isEmpty, "\(id)") }
                if expected.isEmpty {
                    #expect(result.outcome == (allCandidatesValid ? .completeEmpty : .rejected), "\(id)")
                }
                if !expected.isEmpty {
                    #expect(result.outcome == .completeWithResults, "\(id)")
                }
                for (actual, wanted) in zip(result.canonicalCandidates, expected) {
                    #expect(actual.candidate.subject == wanted["subject"], "\(id)")
                    #expect(actual.candidate.predicate == wanted["predicate"], "\(id)")
                    #expect(actual.candidate.object == wanted["object"], "\(id)")
                    #expect(actual.candidate.evidenceQuote == wanted["evidence"], "\(id)")
                    #expect(source.contains(actual.candidate.evidenceQuote), "\(id)")
                    #expect(actual.candidate.evidenceQuote.unicodeScalars.count <= FactGroundingValidator.maximumEvidenceCharacters, "\(id)")
                    #expect(actual.candidate.assertionKind == .asserted, "\(id)")
                    #expect(actual.canonicalValue.normalizedValue == wanted["normalized"], "\(id)")
                    #expect(actual.canonicalValue.polarity.rawValue == wanted["polarity"], "\(id)")
                    #expect(actual.canonicalValue.modality.rawValue == wanted["modality"], "\(id)")
                    #expect(actual.canonicalValue.attribution == wanted["attribution"], "\(id)")
                }
            }
        }
    }
}
