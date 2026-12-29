import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("Stdio nesting depth", .serialized)
struct StdioNestingDepthTests {
    private func response(to frame: Data) async throws -> [String: JSONValue] {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-encoding-depth")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let server = StdioServer(dispatcher: ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ))
        let input = Pipe(), output = Pipe()
        try input.fileHandleForWriting.write(contentsOf: frame)
        try input.fileHandleForWriting.close()
        await server.run(input: input.fileHandleForReading, output: output.fileHandleForWriting)
        try output.fileHandleForWriting.close()
        let response = try output.fileHandleForReading.readToEnd() ?? Data()
        return try #require(JSONValue.parse(response.dropLast()).objectValue)
    }

    @Test func aRepeatedKeyWithATooDeepFirstValueIsAParseError() async throws {
        let frame = "{\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + ",\"a\":1}\n"
        let object = try await response(to: Data(frame.utf8))
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32700))
        #expect(error["message"] == .string("Parse error: nestingTooDeep(deepestAccepted: 127)"))
    }

    @Test func aUTF16BodyIsAParseError() async throws {
        let body = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let frame = Data(body.utf8.flatMap { [$0, 0x00] } + [0x0A])
        let object = try await response(to: frame)
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32700))
        #expect(error["message"] == .string("Parse error: notUTF8"))
    }

    @Test func aUTF8BOMBodyIsAParseError() async throws {
        let body = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let frame = Data([0xEF, 0xBB, 0xBF]) + Data(body.utf8) + Data([0x0A])
        let object = try await response(to: frame)
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32700))
        #expect(error["message"] == .string("Parse error: notUTF8"))
    }

    @Test func aNestingOf127ContainersIsNotAParseError() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-depth-127")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let server = StdioServer(dispatcher: ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ))
        let input = Pipe(), output = Pipe()
        let frame = String(repeating: "[", count: 127) + String(repeating: "]", count: 127) + "\n"
        try input.fileHandleForWriting.write(contentsOf: Data(frame.utf8))
        try input.fileHandleForWriting.close()
        await server.run(input: input.fileHandleForReading, output: output.fileHandleForWriting)
        try output.fileHandleForWriting.close()
        let response = try output.fileHandleForReading.readToEnd() ?? Data()
        let object = try #require(JSONValue.parse(response.dropLast()).objectValue)
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32600))
    }

    @Test func aNestingOf128ContainersIsAParseError() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-depth-128")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let server = StdioServer(dispatcher: ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ))
        let input = Pipe(), output = Pipe()
        let frame = String(repeating: "[", count: 128) + String(repeating: "]", count: 128) + "\n"
        try input.fileHandleForWriting.write(contentsOf: Data(frame.utf8))
        try input.fileHandleForWriting.close()
        await server.run(input: input.fileHandleForReading, output: output.fileHandleForWriting)
        try output.fileHandleForWriting.close()
        let response = try output.fileHandleForReading.readToEnd() ?? Data()
        let object = try #require(JSONValue.parse(response.dropLast()).objectValue)
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(-32700))
        #expect(error["message"] == .string("Parse error: nestingTooDeep(deepestAccepted: 127)"))
    }
}
