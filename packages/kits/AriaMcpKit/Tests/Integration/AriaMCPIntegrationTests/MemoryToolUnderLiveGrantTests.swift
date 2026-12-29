import AriaMCPTestSupport
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite("Memory tool under a live secret grant", .serialized)
struct MemoryToolUnderLiveGrantTests {
    @Test(arguments: ["create", "str_replace", "insert"])
    func memory(_ command: String) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "memory-grant-\(UUID())"))
        defer { Task { try? await kit.close(handle) } }
        let tooling = ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_MEMORY_TOOL": "1"])
        let path = "/memories/grant-\(command).txt"
        if command != "create" {
            let frame = CaptureFrame(
                content: "old body", channel: .actuator, room: "grant-\(command).txt",
                latticeAnchor: .udc("000"), addedBy: "aria-mcp-tests", embeddingModelID: "test-model-v1",
                sensitivity: .normal, provenanceChannel: .mcpAgent, sourceType: .imported, wing: "memories")
            _ = try await kit.capture(handle, frame, mode: .regular, now: Date())
        }
        await tooling.sensitivityUnlockLedger.grantSecret(now: Date())
        var args: [String: JSONValue] = ["command": .string(command), "path": .string(path)]
        let expectedReply: String
        switch command {
        case "create":
            args["file_text"] = .string("new body")
            expectedReply = "File created successfully at: \(path)"
        case "str_replace":
            args["old_str"] = .string("old")
            args["new_str"] = .string("new")
            expectedReply = "The memory file has been edited."
        default:
            args["insert_line"] = .integer(1)
            args["insert_text"] = .string("new body")
            expectedReply = "The file \(path) has been edited."
        }
        let result = try await tooling.dispatch(name: "memory", arguments: .object(args))
        #expect(result.objectValue?["isError"]?.boolValue == false)
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue == expectedReply)
        let drawers = try await kit.recall(
            handle, RecallFrame(filterChain: [.sensitivityAtMost(.secret)], hydrationLevel: .full, limit: 50), now: pinnedCaptureInstant)
        let stored = try #require(drawers.first { $0.tombstonedAt == nil && $0.content.contains("new body") })
        #expect(stored.adjectiveSensitivity == .normal)
    }
}
