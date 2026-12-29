import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

@Suite("Tiny literal full-clause binding")
struct TinyGenericFullClauseTests {
    @Test func preservesNamedSubjectAndVerbatimStatusWithoutInventingASpeaker() async throws {
        let cases: [(String, String, String, Bool)] = [
            ("My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", true),
            ("My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
            ("Caleb Hudson was working on his PhD.", "Caleb Hudson", "was working on his PhD", true),
            ("Alice knows Bob is working on his PhD.", "Alice", "is working on his PhD", false),
            ("Alice knows Bob has a degree.", "Bob", "has a degree", false),
            ("My nephew Caleb Hudson might be working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
            ("My nephew Caleb Hudson is not working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
            ("My nephew Caleb Hudson is working on his PhD. Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
            ("Caleb Hudson is working on his PhD. Alice knows Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
            ("Hello. My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", true),
            ("He is working on his PhD.", "He", "is working on his PhD", false),
            ("\"Caleb Hudson is working on his PhD.\"", "Caleb Hudson", "is working on his PhD", false),
        ]
        for (source, person, value, accepted) in cases {
            let request = ShapedFactRequest(request: .init(sourceID: "clause", sourceDigest: "fixture", sourceText: source,
                eligibleSourceSpans: [.init(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)], maximumFacts: 8),
                sourceRevision: .init(estateID: "fixture", sourceID: "clause", contentDigest: "fixture", contextRevision: "1"),
                shapeIDs: ["other"], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 8))
            let raw = String(decoding: try JSONSerialization.data(withJSONObject: ["other_fact": [["person": person, "value": value]]]), as: UTF8.self)
            let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "tiny", modelVersion: "1.5",
                schemaVersion: "typed-kgfacts-v1", extractorKind: .specializedModel,
                maximumInputCharacters: 20000, maximumFactsPerSource: 8)
            let adapter = TinyFactTemplateAdapter(spec: spec) { _, _ in raw }
            let result = try await adapter.extractShaped(request)
            #expect(result.canonicalCandidates.count == (accepted ? 1 : 0), "\(source)")
            if accepted {
                let fact = try #require(result.canonicalCandidates.first)
                #expect(fact.candidate.subject == person)
                #expect(fact.candidate.object == value)
                #expect(fact.candidate.evidenceQuote == (source.hasPrefix("Hello. ") ? String(source.dropFirst(7)) : source))
                #expect(fact.canonicalValue.attribution == nil)
                #expect(fact.canonicalValue.modality == .factual)
                let grounded = FactGroundingValidator.validate(response: result.response, request: request.request,
                    originalSource: source, expectedSpec: spec)
                #expect(grounded.accepted.count == 1)

            }
        }
    }
}
