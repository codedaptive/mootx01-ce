import Foundation
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// Swift half of the shared vector `Tests/Conformance/mcp_number_tokens_v1.json`
/// Swift is primary: the vector's `wire` tokens are what
/// JSONSerialization writes for each double, in the JSON-RPC frame
/// and in the structured text block (`AriaV2Envelope.appendStructuredText`).
/// The Rust port checks that its reply writers produce the same tokens. Both ports also drive the id-map
/// block and the stdio loop, and read the shared float
/// vector `LocusKit/Tests/Conformance/json_float_parse_v1.json` through the MCP
/// request parser. The HTTP transport's test is in the integration target
/// (Tests/Integration/AriaMCPIntegrationTests/MCPNumberTokenConformanceTests.swift).
@Suite("MCP reply number tokens, shared vector", .serialized)
struct MCPNumberTokenConformanceTests {
    struct Row { let literal: String; let wire: String }

    private func rows() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/mcp_number_tokens_v1.json")
            .standardizedFileURL
        guard let object = try JSONValue.parse(Data(contentsOf: url)).objectValue,
              object["format"]?.stringValue == "mcp-number-tokens-v1",
              let table = object["rows"]?.arrayValue else { throw CocoaError(.fileReadCorruptFile) }
        return try table.map { row in
            guard let literal = row.objectValue?["literal"]?.stringValue,
                  let wire = row.objectValue?["wire"]?.stringValue else { throw CocoaError(.fileReadCorruptFile) }
            return Row(literal: literal, wire: wire)
        }
    }

    /// The double a literal names, read by the reply path's own parser.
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
            #expect(text.contains("\"x\":\(row.wire)}"), "\(row.literal): \(text)")
        }
    }

    @Test func theStructuredTextBlockWritesEachDoubleAsTheVectorToken() throws {
        for row in try rows() {
            let result = JSONValue.object(["content": .array([]),
                                           "structuredContent": .object(["x": .double(try parsed(row.literal))])])
            guard case .array(let blocks)? = AriaV2Envelope.appendStructuredText(result).objectValue?["content"],
                  let text = blocks.last?.objectValue?["text"]?.stringValue else {
                Issue.record("\(row.literal): no structured text block")
                continue
            }
            #expect(text == "{\"x\":\(row.wire)}", "\(row.literal): \(text)")
        }
    }
    @Test func theIDMapBlockWritesEachDoubleAsTheVectorToken() throws {
        for row in try rows() {
            let result = AriaV2DataMobility.appendIDMapBlock(.object(["content": .array([])]),
                from: .object(["id_map": .object(["x": .double(try parsed(row.literal))])]))
            guard case .array(let blocks)? = result.objectValue?["content"],
                  let text = blocks.last?.objectValue?["text"]?.stringValue else {
                Issue.record("\(row.literal): no id-map block")
                continue
            }
            #expect(text == "{\"id_map\":{\"x\":\(row.wire)}}", "\(row.literal): \(text)")
        }
    }

    @Test func theStdioServerWritesADoubleAsTheVectorToken() async throws {
        let server = StdioServer(dispatcher: try await MCPNumberTokenFixture.makeDispatcher())
        for (id, wire) in MCPNumberTokenFixture.doubleIDs {
            let inPipe = Pipe(), outPipe = Pipe()
            try inPipe.fileHandleForWriting.write(contentsOf: Data((MCPNumberTokenFixture.ping(id) + "\n").utf8))
            try inPipe.fileHandleForWriting.close()
            await server.run(input: inPipe.fileHandleForReading, output: outPipe.fileHandleForWriting)
            try outPipe.fileHandleForWriting.close()
            let reply = String(decoding: try outPipe.fileHandleForReading.readToEnd() ?? Data(), as: UTF8.self)
            #expect(MCPNumberTokenFixture.carriesID(reply, wire), "\(id): \(reply)")
        }
    }

    /// The MCP request parser reads every row of the shared float vector to
    /// its bits, except a row past 38 significant digits that Foundation
    /// truncates first (`swiftRequestParseTruncated`; see
    /// `JSONValue.correctlyRoundedDouble`; BUG K-160).
    @Test func theRequestParserReadsTheSharedFloatVector() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../../LocusKit/Tests/Conformance/json_float_parse_v1.json").standardizedFileURL
        guard let table = try JSONValue.parse(Data(contentsOf: url)).objectValue?["rows"]?.arrayValue else {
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
    /// A number past the double range is refused in either sign, as serde_json
    /// refuses it;
    /// JSONSerialization alone returns -infinity for `-1e309`.
    @Test func aNumberPastTheDoubleRangeIsRefused() throws {
        for token in ["1e309", "-1e309", "[-1e309]", "{\"x\":-1e400}"] {
            #expect(throws: (any Error).self, "\(token)") { _ = try JSONValue.parse(Data(token.utf8)) }
        }
        #expect(try JSONValue.parse(Data("-1e308".utf8)) == .double(-1e308))
    }
}
