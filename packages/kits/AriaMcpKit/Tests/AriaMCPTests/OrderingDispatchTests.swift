import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// Tests that ordering="byRelevanceDesc" on moot_memory_search routes to the
/// scored recall pipeline and succeeds.
///
/// LocusKit's Ordering enum has no byRelevanceDesc case; the ARIA layer
/// preserves the client spelling and routes it to the scored recall path
/// (GLKRecallRequest/unionBest), which delivers relevance-ordered results. The
/// LocusKit Ordering enum is used only as a tie-break field within the scored
/// layer; the final result order is driven by scores.
///
/// ## What these tests prove
///
///   A. byRelevanceDesc succeeds — moot_memory_search with ordering=byRelevanceDesc
///      returns isError:false and finds filed memories (not an invalidParams error).
///
///   B. byRelevanceDesc is documented — the moot_memory_search schema description
///      advertises "byRelevanceDesc" so clients can discover the spelling.
///
///   C. Other orderings unchanged — byEventTimeDesc, byEventTimeAsc, byRoomAsc
///      still succeed and unknown orderings still throw invalidParams.
///
///   D. Absent ordering arg — omitting the ordering argument defaults gracefully
///      to the byEventTimeDesc tie-break path.
@Suite("Ordering dispatch", .serialized)
struct OrderingDispatchTests {

    /// Build a ToolDispatcher wired to a fresh in-memory estate.
    private func makeDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "ordering-dispatch-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    /// File a memory and return the assigned drawer id.
    @discardableResult
    private func fileMemory(
        content: String,
        location: String,
        dispatcher: ToolDispatcher
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string(location),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        let id = text.components(separatedBy: "\n").first?
            .replacingOccurrences(of: "filed memory ", with: "") ?? ""
        return id
    }

    // MARK: - A. byRelevanceDesc succeeds

    /// moot_memory_search with ordering="byRelevanceDesc" must NOT throw invalidParams.
    /// The scored recall path handles relevance ordering; the call must succeed and
    /// return found results.
    @Test func byRelevanceDescSucceedsAndFindsMemory() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(
            content: "relevance-ordering-test-content",
            location: "test/room",
            dispatcher: dispatcher
        )
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("relevance-ordering-test-content"),
                "ordering": .string("byRelevanceDesc"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "ordering=byRelevanceDesc must not produce an error result")
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        // S1 header: "found 1 candidate memory, one per line" (ARIA_MCP_INTERFACE.md §11.1)
        #expect(
            text.contains("found 1 candidate memory"),
            "byRelevanceDesc must find the filed memory; got: \(text)"
        )
    }

    /// moot_memory_search with ordering="byRelevanceDesc" on an empty estate
    /// must succeed (isError:false) with zero hits — not invalidParams.
    @Test func byRelevanceDescOnEmptyEstateSucceedsWithZeroHits() async throws {
        let dispatcher = try await makeDispatcher()
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("empty-estate-query"),
                "ordering": .string("byRelevanceDesc"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "byRelevanceDesc on an empty estate must succeed with zero hits")
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(
            text.contains("found 0 candidate memories"),
            "byRelevanceDesc on an empty estate must report zero hits; got: \(text)"
        )
    }

    // MARK: - B. byRelevanceDesc is documented in the schema

    /// The moot_memory_search tool schema must advertise "byRelevanceDesc" in the
    /// ordering field description so clients can discover the spelling.
    @Test func memorySearchSchemaAdvertisesByRelevanceDesc() throws {
        guard let tool = ToolProjection.tools().first(where: { $0.name == "moot_memory_search" }),
              let props = tool.inputSchema.objectValue?["properties"]?.objectValue,
              let orderingProp = props["ordering"]?.objectValue,
              let desc = orderingProp["description"]?.stringValue
        else {
            Issue.record("moot_memory_search must have an ordering property with a description")
            return
        }
        #expect(desc.contains("byRelevanceDesc"),
                "ordering description must mention 'byRelevanceDesc'; got: \(desc)")
    }

    // MARK: - C. Other orderings unchanged

    /// byEventTimeDesc (the default) must succeed.
    @Test func byEventTimeDescSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "byEventTimeDesc-ordering-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("byEventTimeDesc-ordering-test"),
                "ordering": .string("byEventTimeDesc"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "ordering=byEventTimeDesc must succeed")
    }

    /// byEventTimeAsc must succeed.
    @Test func byEventTimeAscSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "byEventTimeAsc-ordering-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("byEventTimeAsc-ordering-test"),
                "ordering": .string("byEventTimeAsc"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "ordering=byEventTimeAsc must succeed")
    }

    /// byRoomAsc must succeed.
    @Test func byRoomAscSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "byRoomAsc-ordering-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("byRoomAsc-ordering-test"),
                "ordering": .string("byRoomAsc"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "ordering=byRoomAsc must succeed")
    }

    /// An unknown ordering value must throw invalidParams (out-of-band fault),
    /// not silently succeed. This ensures the accept-list stays narrow.
    @Test func unknownOrderingThrowsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "ordering": .string("byMagicOrder"),
                ])
            )
            Issue.record("Unknown ordering must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Unknown ordering must throw invalidParams; got code \(error.code)"
            )
        }
    }

    // MARK: - D. Absent ordering arg defaults gracefully

    /// Omitting the ordering arg entirely must succeed — it defaults to the
    /// byEventTimeDesc tie-break, so callers that omit it are unaffected.
    @Test func omittedOrderingSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "no-ordering-arg-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("no-ordering-arg-test")])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "omitted ordering must succeed (default behavior preserved)")
    }
}
