import Foundation
import Testing
@testable import LocusKit

/// Checks the shared vector `Tests/Conformance/json_float_parse_v1.json`: every
/// literal parses to the vector's binary64 bits, through JSONDecoder and as a
/// canonical payload confidence.
@Suite("JSON float parse conformance", .scratchDirectory)
struct JSONFloatParseConformanceTests {
    struct Vector: Decodable {
        struct Row: Decodable { let literal: String; let bits: String; let serdeDefaultOff: Bool? }
        let format: String
        let rows: [Row]
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/json_float_parse_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    @Test func everyLiteralParsesToTheVectorBits() throws {
        let vector = try Self.vector()
        #expect(vector.format == "json-float-parse-v1")
        #expect(vector.rows.count >= 20)
        #expect(vector.rows.contains { $0.literal == "0.48256706998837917" && $0.serdeDefaultOff == true })
        for row in vector.rows {
            let bits = try #require(UInt64(row.bits, radix: 16), "\(row.literal)")
            let document = Data("[\(row.literal)]".utf8)
            // JSONDecoder is the canonical payload's parser. The MCP request
            // parser is checked against the same vector by
            // MCPNumberTokenConformanceTests.theRequestParserReadsTheSharedFloatVector
            // in AriaMcpKit.
            let decoded = try JSONDecoder().decode([Double].self, from: document)
            #expect(decoded.first?.bitPattern == bits, "JSONDecoder \(row.literal)")
        }
    }

    /// Each in-range literal, as the template payload's finder confidence,
    /// decodes to the vector bits (the case `template-confidences` of
    /// `canonical_payload_v1.json` with its finder confidence replaced).
    @Test func everyInRangeLiteralDecodesAsACanonicalConfidence() throws {
        let base = try #require(try CanonicalPayloadConformanceTests.vector().cases.first { $0.name == "template-confidences" })
        let field = "\"finder_confidence\":0.48256706998837917"
        #expect(base.payload.components(separatedBy: field).count == 2)
        for row in try Self.vector().rows {
            let bits = try #require(UInt64(row.bits, radix: 16))
            guard (0...1).contains(Double(bitPattern: bits)) else { continue }
            let payload = base.payload.replacingOccurrences(of: field, with: "\"finder_confidence\":\(row.literal)")
            let value = try #require(FactCanonicalValueStore.decodePayload(Data(payload.utf8)), "\(row.literal)")
            #expect(value.templatePayload?.finderConfidence?.bitPattern == bits, "\(row.literal)")
        }
    }
}
