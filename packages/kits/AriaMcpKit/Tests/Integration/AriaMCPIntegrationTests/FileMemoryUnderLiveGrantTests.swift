import AriaMCPTestSupport
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite("File memory under a live secret grant", .serialized)
struct FileMemoryUnderLiveGrantTests {
    struct Case: Sendable, CustomStringConvertible {
        let name: String
        let legacy: Bool
        let sensitivity: String?
        let expected: AdjectiveSensitivity
        var description: String { name }
    }

    @Test(arguments: [
        Case(name: "v2 omitted", legacy: false, sensitivity: nil, expected: .normal),
        Case(name: "v2 normal", legacy: false, sensitivity: "normal", expected: .normal),
        Case(name: "v2 elevated", legacy: false, sensitivity: "elevated", expected: .elevated),
        Case(name: "legacy omitted", legacy: true, sensitivity: nil, expected: .normal),
        Case(name: "legacy normal", legacy: true, sensitivity: "normal", expected: .normal),
    ])
    func fileMemory(_ row: Case) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "grant-\(UUID())"))
        defer { Task { try? await kit.close(handle) } }
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        let now = Date()
        await tooling.sensitivityUnlockLedger.grantSecret(now: now)
        let marker = "file under live grant \(row.name)"
        var args: [String: JSONValue] = [
            "content": .string(marker), "subject": .string("File under live grant"),
            "location": .string("grant-test"),
        ]
        if let sensitivity = row.sensitivity { args["sensitivity"] = .string(sensitivity) }

        let result: JSONValue
        if row.legacy {
            result = try await tooling.runFileMemory(args, now: now)
        } else {
            let server = ARIA_MCPDispatcher(info: .init(name: "grant-test", version: "test"), tooling: tooling)
            let reply = try #require(await server.handle(JSONRPCRequest(
                id: .integer(1), method: "tools/call", params: .object([
                    "name": .string("moot_file_memory"), "arguments": .object(args),
                ]))))
            guard case .result(let value) = reply.payload else {
                Issue.record("Expected a tool result")
                return
            }
            result = value
        }
        #expect(result.objectValue?["isError"]?.boolValue == false)
        let drawers = try await kit.recall(
            handle, RecallFrame(filterChain: [.sensitivityAtMost(.secret)], hydrationLevel: .full, limit: 50), now: now)
        let stored = try #require(drawers.first { $0.content == marker })
        #expect(stored.adjectiveSensitivity == row.expected)
        if row.legacy {
            let text = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
            #expect(text == "filed memory \(stored.id)\nroom: grant-test\nlineage: \(stored.lineageID.uuidString)")
        } else {
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            let id = try #require(data["memory_id"]?.stringValue)
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("filed memory \(id)"))
            #expect(data["fetch"] == nil)
            #expect(data["placement"]?.objectValue?["room"] == nil)
            #expect(data["sensitivity"] == (row.sensitivity == nil ? .string("normal") : nil))
        }
    }
}
