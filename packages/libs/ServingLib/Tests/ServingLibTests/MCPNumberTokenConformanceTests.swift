import Foundation
import Testing
import ServingLib

@Suite("MCP reply number tokens, shared vector", .serialized)
struct MCPNumberTokenConformanceTests {
    struct Row { let literal: String; let wire: String }

    private static func conformanceURL(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/\(name)")
            .standardizedFileURL
    }

    private func rows() throws -> [Row] {
        guard let object = try JSONValue.parse(Data(contentsOf: Self.conformanceURL("mcp_number_tokens_v1.json"))).objectValue,
              object["format"]?.stringValue == "mcp-number-tokens-v1",
              let table = object["rows"]?.arrayValue else { throw CocoaError(.fileReadCorruptFile) }
        return try table.map { row in
            guard let literal = row.objectValue?["literal"]?.stringValue,
                  let wire = row.objectValue?["wire"]?.stringValue else { throw CocoaError(.fileReadCorruptFile) }
            return Row(literal: literal, wire: wire)
        }
    }

    private func parsed(_ literal: String) throws -> Double {
        guard case .array(let items) = try JSONValue.parse(Data("[\(literal)]".utf8)), items.count == 1 else {
            throw CocoaError(.fileReadCorruptFile)
        }
        switch items[0] {
        case .double(let value): return value
        case .integer(let value): return Double(value)
        default: throw CocoaError(.fileReadCorruptFile)
        }
    }

    @Test func theReplyFrameWritesEachDoubleAsTheVectorToken() throws {
        let table = try rows()
        #expect(table.count >= 20)
        for row in table {
            let value = try parsed(row.literal)
            #expect(value.bitPattern == Double(row.literal)!.bitPattern, "\(row.literal) parsed off")
            let frame = try JSONRPCResponse.ok(.integer(1), .object(["x": .double(value)])).encoded()
            let text = String(decoding: frame, as: UTF8.self)
            #expect(text == #"{"jsonrpc":"2.0","id":1,"result":{"x":\#(row.wire)}}"#, "\(row.literal): \(text)")
        }
    }

    @Test func theRequestParserReadsTheSharedFloatVector() throws {
        guard let table = try JSONValue.parse(Data(contentsOf: Self.conformanceURL("json_float_parse_v1.json"))).objectValue?["rows"]?.arrayValue else {
            throw CocoaError(.fileReadCorruptFile)
        }
        var checked = 0
        for row in table {
            guard let object = row.objectValue, let literal = object["literal"]?.stringValue,
                  let bits = object["bits"]?.stringValue.flatMap({ UInt64($0, radix: 16) }) else {
                throw CocoaError(.fileReadCorruptFile)
            }
            if object["swiftRequestParseTruncated"]?.boolValue == true { continue }
            #expect(try parsed(literal).bitPattern == bits, "\(literal)")
            checked += 1
        }
        #expect(checked >= 25)
    }

    @Test func aNumberPastTheDoubleRangeIsRefused() throws {
        for token in ["1e309", "-1e309", "[-1e309]", "{\"x\":-1e400}"] {
            #expect(throws: (any Error).self, "\(token)") { _ = try JSONValue.parse(Data(token.utf8)) }
        }
        #expect(try JSONValue.parse(Data("-1e308".utf8)) == .double(-1e308))
    }
}
