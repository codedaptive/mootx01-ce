// Pins S-574 NoteIR and PalaceEnvelopePayload mootID decoding against the shared vector file,
// read at run time, hence the integration group.
import Foundation
import Testing
@testable import VaultKit

private struct MootIDVectors: Decodable {
    struct Case: Decodable {
        let name: String
        let json: String
        let expect: String
        let uuid: String?
    }
    let cases: [Case]
}

@Suite("S-574 mootID decode vectors")
struct MootIDDecodeVectorTests {
    private func checkVectors(
        fields: String,
        decode: (Data) throws -> UUID?
    ) throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/moot_id_decode.json")
        let vectors = try JSONDecoder().decode(MootIDVectors.self, from: Data(contentsOf: url))
        #expect(vectors.cases.count == 7)
        for vector in vectors.cases {
            let suffix = vector.json == "{}" ? "}" : ",\(vector.json.dropFirst())"
            let data = Data("{\(fields)\(suffix)".utf8)
            switch vector.expect {
            case "decodes":
                let expected = try #require(vector.uuid.flatMap(UUID.init(uuidString:)), "\(vector.name)")
                #expect(try decode(data) == expected, "\(vector.name)")
            case "absent":
                #expect(try decode(data) == nil, "\(vector.name)")
            case "fails":
                #expect(throws: (any Error).self, "\(vector.name)") {
                    try decode(data)
                }
            default:
                Issue.record("Unknown expectation for \(vector.name): \(vector.expect)")
            }
        }
    }

    @Test func noteIRMootIDVectors() throws {
        try checkVectors(fields: #""stableSourceKey":"key","body":[],"frontmatter":{},"links":[],"tags":[],"originalPath":"""#) {
            try JSONDecoder().decode(NoteIR.self, from: $0).mootID
        }
    }

    @Test func palaceEnvelopePayloadMootIDVectors() throws {
        try checkVectors(fields: #""stableSourceKey":"key","frontmatter":{},"links":[],"tags":[],"originalPath":"","facts":[],"pathComponents":[],"scope":{},"kind":"note""#) {
            try JSONDecoder().decode(PalaceEnvelopePayload.self, from: $0).mootID
        }
    }
}
