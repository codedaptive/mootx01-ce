import Testing
import Foundation
@testable import ContextDistillLib

/// Measures: the complete-form v6 result against the Python goldens, 30 vectors
/// (15 sources, each under the utf8 and estimate counters).
/// Threshold: every vector equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/complete-form-v6.json;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:202 (C-1).
@Test func completePythonGoldenParity() throws {
    struct Fixture: Decodable { let vectors: [Vector] }
    struct Vector: Decodable {
        let name: String, counter: String, source: String, text: String, version: String
        let source_sha256: String, representation_sha256: String
        let visible_refs: Bool
        let original_tokens: Int, output_tokens: Int
    }
    let url = try #require(Bundle.module.url(forResource: "complete-form-v6", withExtension: "json", subdirectory: "Vectors"))
    let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    for vector in fixture.vectors {
        let count: (String) -> Int = { text in
            vector.counter == "utf8" ? text.utf8.count : estimateTokens(text)
        }
        let result = try CompleteContentReducer.distill(vector.source, limits: completeTestLimits, count: count)
        #expect(result.text.utf8.elementsEqual(vector.text.utf8), "\(vector.name) / \(vector.counter)")
        #expect(result.version == vector.version)
        #expect(result.sourceSHA256 == vector.source_sha256)
        #expect(result.representationSHA256 == vector.representation_sha256, "\(vector.name) / \(vector.counter)")
        #expect(result.visibleRefs == vector.visible_refs)
        #expect(result.originalTokens == vector.original_tokens)
        #expect(result.outputTokens == vector.output_tokens, "\(vector.name) / \(vector.counter)")
    }
}
