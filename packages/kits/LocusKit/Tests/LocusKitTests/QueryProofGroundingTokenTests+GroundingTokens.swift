// QueryProofGroundingTokenTests+GroundingTokens.swift
// KGSourceAttributionProof.groundingTokens against FactExtractionKit's shared grounding_tokens_v1 fixture.
import Foundation
import Testing
@testable import LocusKit

extension QueryProofGroundingTokenTests {
    /// LocusKit's token copy produces FactExtractionKit's shared fixture
    /// exactly, the fixture Rust `grounding_tokens` and FEK's Swift copy run.
    @Test func groundingTokensMatchTheSharedFixture() throws {
        struct Fixture: Decodable { struct Case: Decodable { let text: String; let tokens: [String] }; let cases: [Case] }
        // LocusKit/Tests/LocusKitTests/<file> → kits/FactExtractionKit/Tests/Conformance.
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("FactExtractionKit/Tests/Conformance/grounding_tokens_v1.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        #expect(fixture.cases.count == 10)
        for c in fixture.cases {
            #expect(KGSourceAttributionProof.groundingTokens(c.text) == Set(c.tokens.map { Array($0.utf8) }), "\(c.text)")
        }
    }
}
