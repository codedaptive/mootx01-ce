// ServerTests+ToolsListAndCall.swift: tools/list, tools/call round trips and errors, and unknown methods.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension ServerTests {

    // MARK: - tools/list

    @Test func testToolsListReturnsProjectedSurface() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(id: .integer(3), method: "tools/list", params: nil)
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("tools/list returned error")
            return
        }
        let object = try #require(result.objectValue)
        let tools = try #require(object["tools"]?.arrayValue)
        #expect(!tools.isEmpty)
        let names = tools.compactMap { $0.objectValue?["name"]?.stringValue }
        #expect(names.contains("moot_file_memory"))
        #expect(names.contains("moot_memory_search"))
        // No substrate-driven verbs or lexicon names on the surface.
        #expect(!names.contains("moot_capture_drawer"))
        #expect(!names.contains("moot_drawer_recall"))
        #expect(!names.contains(where: { $0.hasPrefix("propose_") }))
        #expect(!names.contains(where: { $0.hasPrefix("associate_") }))
    }

    // MARK: - tools/call: capture then recall

    @Test func testFileMemoryThenSearchRoundTripsThroughTheServer() async throws {
        let dispatcher = try await makeDispatcher()

        // File a memory with the AI-client surface (no infrastructure fields).
        let fileRequest = JSONRPCRequest(
            id: .integer(10),
            method: "tools/call",
            params: .object([
                "name": .string("moot_file_memory"),
                "arguments": .object([
                    "content": .string("aria-mcp end-to-end test row"),
                    "subject": .string("aria-mcp end-to-end test row"),
                    "location": .string("aria-mcp-tests"),
                ]),
            ])
        )
        let fileRaw = await dispatcher.handle(fileRequest)
        let fileResponse = try #require(fileRaw)
        guard case .result(let fileResult) = fileResponse.payload else {
            Issue.record("moot_file_memory returned error: \(fileResponse.payload)")
            return
        }
        let fileObject = try #require(fileResult.objectValue)
        #expect(fileObject["isError"] == .bool(false))

        // Search for the memory using the query surface.
        let searchRequest = JSONRPCRequest(
            id: .integer(11),
            method: "tools/call",
            params: .object([
                "name": .string("moot_memory_search"),
                "arguments": .object([
                    "query": .string("aria-mcp end-to-end test row"),
                ]),
            ])
        )
        let searchRaw = await dispatcher.handle(searchRequest)
        let searchResponse = try #require(searchRaw)
        guard case .result(let searchResult) = searchResponse.payload else {
            Issue.record("moot_memory_search returned error: \(searchResponse.payload)")
            return
        }
        let searchObject = try #require(searchResult.objectValue)
        #expect(searchObject["isError"] == .bool(false))
    }

    // MARK: - tools/call: live verb with nonexistent ID surfaces as result-isError

    /// `moot_erase_memory` for a memory ID with no matching drawer must return
    /// a tool-call result with isError=true (not a JSON-RPC protocol error) so
    /// AI clients can handle the failure gracefully.
    ///
    /// `AriaV2EraseMemoryRequest.init` decodes `memory_id` via `decoder.requireUUID`,
    /// so a non-UUID string is rejected at the argument-decode boundary before the
    /// operation runs. A syntactically valid, freshly-generated UUID that matches no
    /// drawer in the estate reaches the not-found path: `AriaV2MemoryMutations.erase(_:)`
    /// resolves the id through `identifiedDrawer`, and a `MemoryNotFoundError` is
    /// returned as `notFoundRefusal("moot_erase_memory")`, an error envelope with
    /// isError true.
    @Test func testEraseMemoryForNonexistentIDReturnsIsError() async throws {
        let dispatcher = try await makeDispatcher()
        let nonexistentID = UUID().uuidString
        let request = JSONRPCRequest(
            id: .integer(20),
            method: "tools/call",
            params: .object([
                "name": .string("moot_erase_memory"),
                "arguments": .object([
                    "memory_id": .string(nonexistentID),
                    "reason": .string("test erasure of nonexistent row"),
                    "confirmation": .bool(true),
                ]),
            ])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("moot_erase_memory returned JSON-RPC error: \(response.payload)")
            return
        }
        let object = try #require(result.objectValue)
        #expect(object["isError"] == .bool(true))
    }

    // MARK: - tools/call: unknown tool

    @Test func testUnknownToolReturnsMethodNotFoundError() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(30),
            method: "tools/call",
            params: .object([
                "name": .string("imaginary_tool"),
                "arguments": .object([:]),
            ])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .error(let error) = response.payload else {
            Issue.record("unknown tool did not produce JSON-RPC error")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
    }

    // MARK: - tools/call: malformed parameters

    @Test func testToolsCallWithoutNameReturnsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(40),
            method: "tools/call",
            params: .object([:])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .error(let error) = response.payload else {
            Issue.record("missing name did not produce JSON-RPC error")
            return
        }
        #expect(error.code == JSONRPCErrorCode.invalidParams)
    }

    // MARK: - method not found

    @Test func testUnknownMethodReturnsMethodNotFound() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(id: .integer(50), method: "nope/nope", params: nil)
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .error(let error) = response.payload else {
            Issue.record("unknown method did not produce JSON-RPC error")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
    }
}
