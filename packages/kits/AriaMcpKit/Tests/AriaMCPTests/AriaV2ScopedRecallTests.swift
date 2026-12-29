import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// `moot_recall_scoped` on the selected v2 dispatcher: the argument grammar
/// (cue and query both required, unknown keys refused) and the reply shape
/// (the canonical S1 rows under the operation's own tool name). The recipe's
/// scoping behaviour is gated in CognitionKit (`ScopedRecallTests`), where a
/// corpus can be registered; here the estate registers no corpus, so the cue
/// takes the degraded locus-only recall (the estate's newest rows), and these
/// tests assert the grammar and the reply shape only.
@Suite("ARIA v2 scoped recall", .serialized)
struct AriaV2ScopedRecallTests {
    private func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-scoped-recall")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), kit, handle)
    }

    @Test("cue and query are both required and unknown keys are refused")
    func grammar() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        for arguments: [String: JSONValue] in [
            ["query": .string("aunt email")],
            ["cue": .string("Bruno Petrov")],
            ["cue": .string("Bruno Petrov"), "query": .string("aunt email"), "depth": .integer(3)],
            ["cue": .string(""), "query": .string("aunt email")],
        ] {
            // A refusal at decode is a thrown JSON-RPC invalid-params error; a
            // refusal after decode is an isError result. Either is the gate.
            do {
                let result = try await dispatcher.dispatch(name: "moot_recall_scoped", arguments: .object(arguments))
                let isError = result.objectValue?["isError"]?.boolValue ?? false
                let hasError = result.objectValue?["error"] != nil
                #expect(isError || hasError, "refused: \(arguments)")
            } catch let error as JSONRPCError {
                #expect(error.code == -32602, "invalid params for \(arguments); got \(error.code)")
            }
        }
    }

    @Test("a well-formed call answers on the ranked surface under its own name")
    func replyShape() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        _ = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string("Bruno Petrov said the aunt email address is aunt@example.com"),
            "subject": .string("Bruno Petrov aunt email"),
            "location": .string("family"),
        ]))
        let result = try await dispatcher.dispatch(name: "moot_recall_scoped", arguments: .object([
            "cue": .string("Bruno Petrov"), "query": .string("aunt email address"), "limit": .integer(5),
        ]))
        let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
        #expect(structured["tool"] == .string("moot_recall_scoped"))
        #expect(structured["error"] == nil)
        let rows = try #require(structured["data"]?.objectValue?["results"]?.arrayValue)
        for row in rows {
            let object = try #require(row.objectValue)
            #expect(object["id"]?.stringValue != nil)
            #expect(["hit", "fact", "fact-match", "tunnel"].contains(object["retrievalSource"]?.stringValue ?? ""),
                    "every row says how it entered the scope")
        }
        let text = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(text.contains("scoped recall"), "the count line names the operation; got: \(text.prefix(120))")
    }
}
