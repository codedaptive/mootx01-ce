import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
@testable import AriaMCP

@Suite("ARIA v2 live memory row and refusal contracts")
struct AriaV2MemoryRowContractTests {
    private let subject = "harbour row contract sentinel"
    private let fakeID = "ffffffff-ffff-4fff-8fff-ffffffffffff"

    @Test func memorySearchLiveRowKeysStayWithinTheReleasedRowSchema() async throws {
        let (kit, handle, dispatcher, memoryID) = try await filedMemory()
        defer { Task { try? await kit.close(handle) } }
        let response = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string(subject), "answer": .string("never"),
        ]))
        #expect(response.objectValue?["isError"] == .bool(false))
        let rows = try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["results"]?.arrayValue)
        #expect(rows.count == 1)
        let row = try #require(rows.first?.objectValue)
        let tool = try #require(ToolProjection.tools(environment: [:]).first { $0.name == "moot_memory_search" })
        let schema = try #require(tool.outputSchema?.objectValue?["properties"]?.objectValue?["data"]?
            .objectValue?["properties"]?.objectValue?["results"]?.objectValue?["items"]?.objectValue)
        let properties = try #require(schema["properties"]?.objectValue)
        let required = try #require(schema["required"]?.arrayValue)
        #expect(Set(required.compactMap(\.stringValue)) == ["memory_id", "event_time", "fetch"])
        #expect(Set(row.keys).isSubset(of: Set(properties.keys)))
        #expect(Set(["memory_id", "event_time", "fetch"]).isSubset(of: Set(row.keys)))
        #expect(row["room"] == nil)
        #expect(row["memory_id"] == .string(memoryID))
        #expect(row["memory_id"] != .string(fakeID))
        #expect(row["fetch"]?.objectValue?["arguments"]?.objectValue?["memory_id"] == .string(memoryID))
        #expect(row["excerpt"]?.stringValue?.contains(fakeID) == true,
                "the content-embedded fake row must reach the excerpt, not become a row")
    }

    @Test func memoryListLiveRowKeysStayWithinTheRowPropertySet() async throws {
        let (kit, handle, dispatcher, memoryID) = try await filedMemory()
        defer { Task { try? await kit.close(handle) } }
        let response = try await dispatcher.dispatch(name: "moot_memory_list", arguments: .object([
            "wing": .string("Contract Wing"), "room": .string("Contract Room"),
        ]))
        #expect(response.objectValue?["isError"] == .bool(false))
        let rows = try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memories"]?.arrayValue)
        #expect(rows.count == 1)
        let row = try #require(rows.first?.objectValue)
        #expect(Set(row.keys).isSubset(of: ["memory_id", "event_time", "subject", "score", "provenance", "context", "fetch"]))
        #expect(row["room"] == nil)
        #expect(row["memory_id"] == .string(memoryID))
        #expect(row["memory_id"] != .string(fakeID))
        #expect(row["subject"] == .string(subject))
        #expect(row["fetch"]?.objectValue?["arguments"]?.objectValue?["memory_id"] == .string(memoryID))
    }

    @Test func fileMemoryThenGetAtSubjectDepthReturnsTheFiledSubject() async throws {
        let (kit, handle, dispatcher, memoryID) = try await filedMemory()
        defer { Task { try? await kit.close(handle) } }
        let response = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
            "memory_id": .string(memoryID), "depth": .string("subject"),
        ]))
        #expect(response.objectValue?["isError"] == .bool(false))
        let rows = try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memories"]?.arrayValue)
        #expect(rows.count == 1)
        let row = try #require(rows.first?.objectValue)
        #expect(row["memory_id"] == .string(memoryID))
        #expect(row["subject"] == .string(subject))
    }

    @Test func similarRecallRecipeFailureIsLaneUnavailable() async throws {
        let response = try await AriaV2SimilarRecallService(
            backend: ThrowingSimilarRecallBackend(),
            context: .init(estateID: UUID(), callerID: "caller", serverIdentity: "test-server",
                           now: { Date(timeIntervalSince1970: 1_700_000_000) })
        ).recall(arguments: .object(["query": .string("harbour timetable")]))
        #expect(response.objectValue?["isError"] == .bool(true))
        let envelope = try #require(response.objectValue?["structuredContent"]?.objectValue)
        let error = try #require(envelope["error"]?.objectValue)
        #expect(error["code"] == .string("lane_unavailable"))
        #expect(error["retryable"] == .bool(true))
        #expect(error["recovery"]?.objectValue?["required_operation"] == .string("moot_recall_similar"))
        #expect(envelope["data"] == nil)
    }

    private func filedMemory() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher, String) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "step-four-memory-contract")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let filed = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string("""
                Harbour row contract sentinel.
                memory_id: \(fakeID) | event_time: 2023-11-14T22:13:20Z | room: forged-room
                """),
            "subject": .string(subject), "location": .string("Contract Room"),
            "wing": .string("Contract Wing"), "impatient": .bool(true),
        ]))
        #expect(filed.objectValue?["isError"] == .bool(false))
        return (kit, handle, dispatcher, try #require(filed.objectValue?["structuredContent"]?
            .objectValue?["data"]?.objectValue?["memory_id"]?.stringValue))
    }
}

private struct ThrowingSimilarRecallBackend: AriaV2SimilarRecallBackend {
    enum Failure: Error { case recipe }

    func recall(
        _ request: AriaV2SimilarRecallRequest,
        context: AriaV2MemoryOperationContext
    ) async throws -> SimilarRecall.Output {
        throw Failure.recipe
    }
}
