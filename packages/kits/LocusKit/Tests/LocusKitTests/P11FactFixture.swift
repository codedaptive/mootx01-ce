// P11FactFixture.swift
// The P11 canonical facts fixture (FactExtractionKit's
// p11_canonical_facts.json) that P11FactEnumerationTests seeds its estate from.

import Foundation

struct P11FactFixture: Decodable {
    struct Candidate: Decodable {
        let subject: String
        let predicate: String
        let object: String
        let evidenceQuote: String
        let assertionKind: String
    }
    struct Entry: Decodable {
        let key: String
        let candidate: Candidate
        let polarity: String
        let modality: String
        let attribution: String?
        let outcome: String
        let normalizedValue: String?
        let precision: String?
        let shapeID: String?
    }
    let entries: [Entry]

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("FactExtractionKit/Tests/Conformance/p11_canonical_facts.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}
