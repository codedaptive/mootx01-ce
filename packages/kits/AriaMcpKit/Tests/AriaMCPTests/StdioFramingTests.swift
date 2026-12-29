import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// Coverage that the stdio loop pipes one newline-delimited request
/// frame through the dispatcher and writes one newline-delimited
/// response frame back, with stdout staying clean JSON-RPC.
///
/// The tests run the server against an in-memory pipe pair instead of
/// the process's real stdin/stdout so they can assert against the
/// bytes that would have been written.
///
/// `.serialized`: each case drives a real `Pipe()` pair and the stdio
/// read loop end-to-end; concurrent cases would contend on the pipe
/// plumbing, so the suite runs one case at a time.
@Suite("Stdio framing", .serialized)
struct StdioFramingTests {

    @Test func testInitializeRoundTripsOverPipes() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-pipe-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
        let server = StdioServer(dispatcher: dispatcher)

        let inPipe = Pipe()
        let outPipe = Pipe()

        // Stage one inbound frame, then close the write side so the
        // server's read loop sees EOF and the await returns.
        let frame: JSONValue = .object([
            "jsonrpc": .string("2.0"),
            "id": .integer(1),
            "method": .string("initialize"),
            "params": .object(["protocolVersion": .string("2024-11-05")]),
        ])
        var payload = try frame.encoded()
        payload.append(0x0A)
        try inPipe.fileHandleForWriting.write(contentsOf: payload)
        try inPipe.fileHandleForWriting.close()

        await server.run(
            input: inPipe.fileHandleForReading,
            output: outPipe.fileHandleForWriting
        )
        try outPipe.fileHandleForWriting.close()

        let response = try outPipe.fileHandleForReading.readToEnd() ?? Data()
        // Server must terminate every response with a single newline.
        #expect(response.last == 0x0A)
        let trimmed = response.dropLast()
        let parsed = try JSONValue.parse(trimmed)
        let object = try #require(parsed.objectValue)
        #expect(object["jsonrpc"] == .string("2.0"))
        #expect(object["id"] == .integer(1))
        #expect(object["result"] != nil)
    }

    @Test func testToolsListRoundTripsOverPipes() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-pipe-tests-2")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
        let server = StdioServer(dispatcher: dispatcher)

        let inPipe = Pipe()
        let outPipe = Pipe()
        let frame: JSONValue = .object([
            "jsonrpc": .string("2.0"),
            "id": .integer(7),
            "method": .string("tools/list"),
        ])
        var payload = try frame.encoded()
        payload.append(0x0A)
        try inPipe.fileHandleForWriting.write(contentsOf: payload)
        try inPipe.fileHandleForWriting.close()

        // Drain the output pipe concurrently: the tools/list response
        // exceeds the kernel pipe buffer, so `StdioServer.write`'s blocking
        // write(2) deadlocks if nothing reads until server.run() returns.
        // readToEnd() consumes as the server writes and returns on the EOF
        // delivered by the explicit close below.
        let drain = Task {
            (try? outPipe.fileHandleForReading.readToEnd()) ?? Data()
        }
        await server.run(
            input: inPipe.fileHandleForReading,
            output: outPipe.fileHandleForWriting
        )
        try outPipe.fileHandleForWriting.close()

        let response = await drain.value
        #expect(response.last == 0x0A)
        let parsed = try JSONValue.parse(response.dropLast())
        let object = try #require(parsed.objectValue)
        let result = try #require(object["result"]?.objectValue)
        let tools = try #require(result["tools"]?.arrayValue)
        #expect(!tools.isEmpty, "tools/list must project the tool surface")
    }

    @Test func v2ToolsListAndMonitoringStatusRoundTripOverPipes() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-stdio-transport-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let server = StdioServer(dispatcher: ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ))

        let listFrame: JSONValue = .object([
            "jsonrpc": .string("2.0"), "id": .integer(1), "method": .string("tools/list"),
        ])
        let monitoringFrame: JSONValue = .object([
            "jsonrpc": .string("2.0"), "id": .integer(2), "method": .string("tools/call"),
            "params": .object([
                "name": .string("moot_monitoring_status"), "arguments": .object([:]),
            ]),
        ])
        var payload = try listFrame.encoded()
        payload.append(0x0A)
        payload.append(try monitoringFrame.encoded())
        payload.append(0x0A)

        let input = Pipe(), output = Pipe()
        try input.fileHandleForWriting.write(contentsOf: payload)
        try input.fileHandleForWriting.close()
        let drain = Task { (try? output.fileHandleForReading.readToEnd()) ?? Data() }
        await server.run(input: input.fileHandleForReading, output: output.fileHandleForWriting)
        try output.fileHandleForWriting.close()

        let response = await drain.value
        let replies = response.split(separator: 0x0A).filter { !$0.isEmpty }
        #expect(replies.count == 2)
        let decoded = try replies.map { try JSONValue.parse(Data($0)) }
        let byID: [Int64: [String: JSONValue]] = Dictionary(uniqueKeysWithValues: decoded.compactMap { value in
            guard let object = value.objectValue, let id = object["id"]?.integerValue else { return nil }
            return (id, object)
        })
        let listResult = try #require(byID[1]?["result"]?.objectValue)
        let listedNames = Set((try #require(listResult["tools"]?.arrayValue)).compactMap {
            $0.objectValue?["name"]?.stringValue
        })
        #expect(listedNames == Set(ToolProjection.tools(environment: [:]).map(\.name)))
        #expect(listedNames.contains("moot_monitoring_status"))

        let callResult = try #require(byID[2]?["result"]?.objectValue)
        let structured = try #require(callResult["structuredContent"]?.objectValue)
        #expect(structured["surface_version"] == JSONValue.string("v2"))
        #expect(structured["tool"] == JSONValue.string("moot_monitoring_status"))
        #expect(structured["meta"]?.objectValue?["effect"] == JSONValue.string("read"))
    }

    /// Verifies the frame size cap: a frame that exceeds the cap
    /// without a newline terminator causes the server to close input cleanly
    /// rather than growing the buffer unboundedly. The writer gets no response
    /// (the server never dispatched a frame) and the server exits without panic.
    @Test func testOversizedFrameClosesInputCleanly() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-oversize-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
        let server = StdioServer(dispatcher: dispatcher)

        // Use a small maxFrameBytes so the test runs quickly without allocating 4 MiB:
        // 64 bytes cap, 65 bytes payload: same logic, much less memory. A 4 MiB payload
        // written to a pipe nobody reads would block in write(2) once the pipe buffer
        // fills.
        let smallCap = 64
        let smallPayload = Data(repeating: 0x42 /* 'B' */, count: smallCap + 1)

        let inPipe = Pipe()
        let outPipe = Pipe()
        try inPipe.fileHandleForWriting.write(contentsOf: smallPayload)
        try inPipe.fileHandleForWriting.close()

        await server.run(
            input: inPipe.fileHandleForReading,
            output: outPipe.fileHandleForWriting,
            maxFrameBytes: smallCap
        )
        try outPipe.fileHandleForWriting.close()

        // No newline was ever sent, so no frame was dispatched — output must be empty.
        let response = try outPipe.fileHandleForReading.readToEnd() ?? Data()
        #expect(response.isEmpty, "oversized frame with no newline must produce no response; got \(response.count) bytes")
    }

    @Test func testParseErrorEmitsNullIDResponse() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-pipe-tests-3")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
        let server = StdioServer(dispatcher: dispatcher)

        let inPipe = Pipe()
        let outPipe = Pipe()
        // Garbage line: not valid JSON.
        try inPipe.fileHandleForWriting.write(contentsOf: Data("{ not json\n".utf8))
        try inPipe.fileHandleForWriting.close()

        await server.run(
            input: inPipe.fileHandleForReading,
            output: outPipe.fileHandleForWriting
        )
        try outPipe.fileHandleForWriting.close()

        let response = try outPipe.fileHandleForReading.readToEnd() ?? Data()
        let parsed = try JSONValue.parse(response.dropLast())
        let object = try #require(parsed.objectValue)
        #expect(object["id"] == .null)
        let error = try #require(object["error"]?.objectValue)
        #expect(error["code"] == .integer(Int64(JSONRPCErrorCode.parseError)))
    }

    @Test(arguments: [
        ("\r\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\r\n", 1),
        ("\r\r\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\r\n", 1),
        ("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}", 1), ("\r", 0),
    ])
    func finalLineFraming(input bytes: String, replies expected: Int) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-cr-framing-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let server = StdioServer(dispatcher: ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        ))
        let input = Pipe(), output = Pipe()
        try input.fileHandleForWriting.write(contentsOf: Data(bytes.utf8))
        try input.fileHandleForWriting.close()
        await server.run(input: input.fileHandleForReading, output: output.fileHandleForWriting)
        try output.fileHandleForWriting.close()

        let response = try output.fileHandleForReading.readToEnd() ?? Data()
        guard expected == 1 else { #expect(response.isEmpty); return }
        let replies = response.split(separator: 0x0A)
        #expect(replies.count == 1)
        let reply = try #require(replies.last)
        let object = try #require(JSONValue.parse(Data(reply)).objectValue)
        #expect(object["jsonrpc"] == .string("2.0"))
        #expect(object["id"] == .integer(1))
        #expect(object["result"] != nil)
        #expect(object["error"] == nil)
    }
}
