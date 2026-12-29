// AriaV2ProposedTunnelParityTests.swift: the proposed-tunnel parity suite, its dispatch harness, and the link reply gate.
//
// Gate tests for the proposed-tunnel lifecycle path through the v2 surface.
// Filing, linking and search are driven through ToolDispatcher.dispatch (the
// entry point the shipped server reaches). The user's verdicts are not
// reachable there, since the public lane never acts as the user, so they run
// on AriaV2MemoryMutations under a context carrying the trusted user:
//   1. Link with proposed=true → minted tunnel id, no lifecycle echo.
//   2. moot_review_tunnel accept → active tunnel visible to search.
//   3. moot_review_tunnel reject → withdrawn tunnel invisible to search.
// Gates 2 and 3 live in AriaV2ProposedTunnelParityTests+Review.swift.
//
// These exact literals must match the Rust gate in
// aria_v2_wire_parity_tests.rs. Change both or neither.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 proposed tunnel parity", .serialized)
struct AriaV2ProposedTunnelParityTests {
    // MARK: - Harness

    /// Build a ToolDispatcher wired to a clean in-memory estate.
    func makeDispatcher(serverIdentity: String = "proposed-tunnel-tests") async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "proposed-tunnel-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle, serverIdentity: serverIdentity)
    }

    /// `moot_review_tunnel` as the user, on the dispatcher's estate.
    func reviewAsUser(_ dispatcher: ToolDispatcher, tunnelID: String, decision: String) async throws -> JSONValue {
        let context = AriaV2MemoryOperationContext(
            estateID: dispatcher.handle.estateUUID, callerID: AriaV2ReviewTunnelRequest.userReviewer,
            serverIdentity: "proposed-tunnel-tests").actingAsTrustedUser(AriaV2TrustedUser())
        return try await AriaV2MemoryMutations(kit: dispatcher.kit, handle: dispatcher.handle, context: context)
            .review(arguments: .object(["tunnel_id": .string(tunnelID), "decision": .string(decision)]))
    }

    /// File a memory and return its row ID, parsed from the "filed memory <id>" line.
    func fileMemory(_ dispatcher: ToolDispatcher, content: String) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string("proposed-tunnel-tests"),
            ])
        )
        guard let obj = result.objectValue, obj["isError"]?.boolValue != true else {
            let msg = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? "unknown"
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "moot_file_memory failed: \(msg)")
        }
        let firstLine = obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue?
            .split(separator: "\n").first.map(String.init) ?? ""
        let id = firstLine.replacingOccurrences(of: "filed memory ", with: "")
        guard !id.isEmpty, id != firstLine else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "could not parse memory ID from: \(firstLine)")
        }
        return id
    }

    /// Extract `structuredContent.data` from a dispatch result.
    func data(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    /// Extract the envelope text from content[0].text.
    func contentText(_ result: JSONValue) -> String? {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
    }

    /// Count outgoing connections for a memory via moot_connection_search.
    func connectionCount(_ dispatcher: ToolDispatcher, memoryID: String) async throws -> Int {
        let result = try await dispatcher.dispatch(
            name: "moot_connection_search",
            arguments: .object(["memory_id": .string(memoryID), "direction": .string("outgoing")])
        )
        return data(result)?["edges"]?.arrayValue?.count ?? 0
    }

    // MARK: - Gate tests

    /// The lifecycle is returned only when the caller omitted `proposed`.
    @Test("link reply keys reflect whether proposed was sent", arguments: [false, true])
    func linkReplyKeysFollowProposedArgument(_ sentProposed: Bool) async throws {
        let dispatcher = try await makeDispatcher()
        let fromID = try await fileMemory(dispatcher, content: "source drawer for link")
        let toID = try await fileMemory(dispatcher, content: "target drawer for link")
        var arguments: [String: JSONValue] = [
            "from_id": .string(fromID), "to_id": .string(toID), "relationship": .string("relates"),
        ]
        if sentProposed { arguments["proposed"] = .bool(true) }
        let result = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object(arguments))
        #expect(result.objectValue?["isError"] == .bool(false), "\(result)")
        let replyData = try #require(data(result))
        let tunnelID = try #require(replyData["tunnel_id"]?.stringValue)
        #expect(!tunnelID.isEmpty)
        if sentProposed {
            #expect(Set(replyData.keys) == Set(["tunnel_id"]))
            #expect(contentText(result) == "Proposed tunnel \(tunnelID); review it with moot_review_tunnel.")
        } else {
            #expect(Set(replyData.keys) == Set(["tunnel_id", "lifecycle"]))
            let search = try await dispatcher.dispatch(name: "moot_connection_search", arguments: .object([
                "memory_id": .string(fromID), "direction": .string("outgoing"),
            ]))
            let edge = try #require(data(search)?["edges"]?.arrayValue?.first?.objectValue)
            #expect(edge["tunnel_id"] == .string(tunnelID))
            #expect(edge["lifecycle"] == .string("active"))
            #expect(replyData["lifecycle"] == edge["lifecycle"])
            #expect(contentText(result) == "Linked memories with tunnel \(tunnelID).")
        }
    }
}
