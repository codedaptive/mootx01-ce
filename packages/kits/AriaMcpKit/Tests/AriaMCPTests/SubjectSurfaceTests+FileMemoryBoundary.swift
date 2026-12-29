// SubjectSurfaceTests+FileMemoryBoundary.swift: live moot_file_memory refusals for empty subjects, empty content or location, and a foreign estate.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SubjectSurfaceTests {

    private func liveFileMemoryReply(
        tooling: ToolDispatcher, arguments: [String: JSONValue]
    ) async throws -> JSONRPCResponse {
        let server = ARIA_MCPDispatcher(
            info: .init(name: "subject-surface-tests", version: "test"), tooling: tooling)
        return try #require(await server.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object([
                "name": .string("moot_file_memory"), "arguments": .object(arguments),
            ]))))
    }

    private func assertEmptySubjectContractError(_ subject: String) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-empty"))
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        var arguments: [String: JSONValue] = [
            "content": .string("some content"), "subject": .string(String(repeating: "x", count: 121)),
            "location": .string("subject-tests"),
        ]
        let oversizeReply = try await liveFileMemoryReply(tooling: tooling, arguments: arguments)
        arguments["subject"] = .string(subject)
        let reply = try await liveFileMemoryReply(tooling: tooling, arguments: arguments)
        guard case .error(let oversize) = oversizeReply.payload,
              case .error(let error) = reply.payload else {
            Issue.record("empty and oversized subjects must be JSON-RPC errors")
            return
        }
        #expect(error.code == -32602)
        #expect(error.data?.objectValue?["path"]?.stringValue == "$.subject")
        #expect(error.message == "exceeds the subject length contract")
        #expect(error.data?.objectValue?["correction"]?.stringValue == "provide at most 120 grapheme clusters")
        #expect(error == oversize)
    }

    @Test func fileMemoryEmptySubjectReturnsContractError() async throws {
        try await assertEmptySubjectContractError("")
    }

    @Test func fileMemoryWhitespaceSubjectReturnsContractError() async throws {
        try await assertEmptySubjectContractError("   ")
    }

    @Test func fileMemoryEmptyContentAndLocationKeepNonemptyErrors() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "content-location-empty"))
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        for key in ["content", "location"] {
            for empty in ["", "   "] {
                var arguments: [String: JSONValue] = [
                    "content": .string("some content"), "subject": .string("a subject"),
                    "location": .string("subject-tests"),
                ]
                arguments[key] = .string(empty)
                let reply = try await liveFileMemoryReply(tooling: tooling, arguments: arguments)
                guard case .error(let error) = reply.payload else {
                    Issue.record("empty content or location must be a JSON-RPC error")
                    continue
                }
                #expect(error.code == -32602)
                #expect(error.data?.objectValue?["path"]?.stringValue == "$.\(key)")
                #expect(error.message == "Argument '\(key)' must not be empty.")
                #expect(error.data?.objectValue?["correction"] == nil)
            }
        }
    }

    @Test func fileMemoryNonDefaultEstateIdIsRefused() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "file-foreign-estate")
        let handle = try await openEstate(in: kit, owner: owner)
        let other = try await openEstate(in: kit, owner: owner)
        let tooling = ToolDispatcher(kit: kit, handle: handle).registering(other)
        let arguments: [String: JSONValue] = [
            "content": .string("foreign estate filing"), "subject": .string("foreign estate filing"),
            "location": .string("lab"), "estate_id": .string(other.estateUUID.uuidString),
        ]
        let response = try await liveFileMemoryReply(tooling: tooling, arguments: arguments)
        guard case .result(let result) = response.payload else {
            Issue.record("foreign estate must be a tool refusal, not a JSON-RPC error")
            return
        }
        #expect(result.objectValue?["isError"]?.boolValue == true)
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"]?.stringValue == "invalid_argument")
        #expect(error["message"]?.stringValue == "The requested estate is not available to this caller.")
        #expect(error["retryable"]?.boolValue == false)
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
            == "The requested estate is not available to this caller.")
        let server = ARIA_MCPDispatcher(
            info: .init(name: "subject-surface-tests", version: "test"), tooling: tooling)
        let searchReply = try #require(await server.handle(JSONRPCRequest(
            id: .integer(2), method: "tools/call",
            params: .object([
                "name": .string("moot_memory_search"),
                "arguments": .object([
                    "query": .string("foreign estate"), "estate_id": .string(other.estateUUID.uuidString),
                ]),
            ]))))
        guard case .result(let search) = searchReply.payload else {
            Issue.record("foreign-estate search must be a tool refusal")
            return
        }
        #expect(search.objectValue?["isError"]?.boolValue == true)
        #expect(search.objectValue?["structuredContent"]?.objectValue?["error"]
            == result.objectValue?["structuredContent"]?.objectValue?["error"])
        #expect(search.objectValue?["content"]?.arrayValue?.first
            == result.objectValue?["content"]?.arrayValue?.first)
    }
}
