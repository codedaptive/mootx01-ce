import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("Recall query echo through tools/call", .scratchDirectory, .serialized)
struct EchoQueryTests {
    static let tools = ["moot_recall_distilled", "moot_recall_vague", "moot_recall_walk"]
    static let queries = ["echo query", "  echo\r\nquery\rtwo\nthree  ", " \t echo  query \t "]

    @Test(arguments: tools)
    func echoQueryAbsentMatchesOriginalBytes(_ tool: String) async throws {
        let (kit, handle, server) = try await session()
        defer { Task { try? await kit.close(handle) } }
        let reply = try await call(server, tool: tool, query: "echo query")
        let vector = try #require(AriaV2LiveReplyTextParityTests.vectors().first {
            $0.tool == tool && $0.variant == "echo_absent"
        })
        #expect(try text(reply) == vector.text)
        #expect(reply.objectValue?["isError"] == .bool(false))
    }

    @Test(arguments: tools)
    func echoQueryFalseMatchesAbsentReply(_ tool: String) async throws {
        let (kit, handle, server) = try await session()
        defer { Task { try? await kit.close(handle) } }
        let absent = try await call(server, tool: tool, query: "echo query")
        let off = try await call(server, tool: tool, query: "echo query", echo: .bool(false))
        #expect(off == absent, "False must preserve the complete default reply, including structuredContent and its text mirror")
    }

    @Test(arguments: tools, queries)
    func echoQueryOptInChangesOnlySecondLine(_ tool: String, _ query: String) async throws {
        let (kit, handle, server) = try await session()
        defer { Task { try? await kit.close(handle) } }
        let absent = try await call(server, tool: tool, query: query)
        let echoed = try await call(server, tool: tool, query: query, echo: .bool(true))
        let originalText = try text(absent)
        var lines = try text(echoed).components(separatedBy: "\n")
        let searched = tool == "moot_recall_vague" ? query.trimmingCharacters(in: .whitespacesAndNewlines) : query
        let expected = searched.replacingOccurrences(of: "\r\n", with: " ")
            .replacingOccurrences(of: "\r", with: " ").replacingOccurrences(of: "\n", with: " ")
        try #require(lines.count >= 2)
        #expect(lines.remove(at: 1) == "query: " + expected)
        #expect(lines.joined(separator: "\n") == originalText)
        #expect(echoed.objectValue?["structuredContent"] == absent.objectValue?["structuredContent"])
        var object = try #require(echoed.objectValue)
        var content = try #require(object["content"]?.arrayValue)
        var first = try #require(content[0].objectValue)
        first["text"] = .string(lines.joined(separator: "\n"))
        content[0] = .object(first)
        object["content"] = .array(content)
        #expect(JSONValue.object(object) == absent, "No other reply byte or field may change")
    }

    @Test(arguments: tools, [JSONValue.string("true"), .integer(1), .null])
    func echoQueryRequiresBoolean(_ tool: String, _ value: JSONValue) async throws {
        let (kit, handle, server) = try await session()
        defer { Task { try? await kit.close(handle) } }
        let response = try #require(await server.handle(request(tool, query: "echo query", echo: value)))
        guard case .error(let error) = response.payload else {
            Issue.record("A non-boolean echo_query must fail at decode"); return
        }
        #expect(error.code == JSONRPCErrorCode.invalidParams)
        #expect(error.data?.objectValue?["path"] == .string("$.echo_query"))
        #expect(error.message == "Argument 'echo_query' must be a boolean.")
    }

    @Test(arguments: ["moot_memory_search", "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped", "moot_recall_composed", "moot_recall_shaped"])
    func echoQueryRemainsUndeclaredOnOtherRecalls(_ tool: String) async throws {
        let (kit, handle, server) = try await session()
        defer { Task { try? await kit.close(handle) } }
        let response = try #require(await server.handle(request(tool, query: "echo query", echo: .bool(true))))
        guard case .error(let error) = response.payload else {
            Issue.record("echo_query is only declared on distilled, vague and walk"); return
        }
        #expect(error.code == JSONRPCErrorCode.invalidParams)
        #expect(error.data?.objectValue?["path"] == .string("$.echo_query"))
        #expect(error.message == "Unknown argument 'echo_query'.")
    }

    private func session() async throws -> (GeniusLocusKit, EstateHandle, ARIA_MCPDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "echo-query")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let tooling = ToolDispatcher(kit: kit, handle: handle, environment: [BenchClock.envKey: "1970-01-01T00:00:00Z"])
        return (kit, handle, ARIA_MCPDispatcher(info: .init(name: "echo-query", version: "test"), tooling: tooling))
    }

    private func request(_ tool: String, query: String, echo: JSONValue? = nil) -> JSONRPCRequest {
        var arguments: [String: JSONValue] = ["query": .string(query), "limit": .integer(3)]
        if let echo { arguments["echo_query"] = echo }
        return JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string(tool), "arguments": .object(arguments)]))
    }

    private func call(_ server: ARIA_MCPDispatcher, tool: String, query: String, echo: JSONValue? = nil) async throws -> JSONValue {
        let response = try #require(await server.handle(request(tool, query: query, echo: echo)))
        guard case .result(let result) = response.payload else {
            Issue.record("tools/call must succeed: \(response.payload)")
            throw EchoQueryFailure.refused
        }
        try #require(result.objectValue?["isError"] == .bool(false), "\(result)")
        return result
    }

    private func text(_ reply: JSONValue) throws -> String {
        try #require(reply.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
    }
}

private enum EchoQueryFailure: Error { case refused }
