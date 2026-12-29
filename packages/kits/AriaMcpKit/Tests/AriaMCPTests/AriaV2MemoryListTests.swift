// AriaV2MemoryListTests.swift: the memory-list cursor session: its fixtures, foreign-estate refusal, the cross-port revision vector and UUID-byte sorting.
import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKitInMemory
import PersistenceKit
import Testing
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 memory-list cursor session")
struct AriaV2MemoryListTests {
    let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!

    let firstID = UUID(uuidString: "00000000-0000-4000-8000-000000000001")!

    let secondID = UUID(uuidString: "00000000-0000-4000-8000-000000000002")!

    let thirdID = UUID(uuidString: "00000000-0000-4000-8000-000000000003")!

    let now = Date(timeIntervalSince1970: 1_700_000_000)

    func authorization(_ context: String = "context") -> AriaV2MemoryListAuthorization {
        .init(callerID: "caller", contextID: context, policyVersion: "memory-list-v1")
    }

    /// Rows without an explicit event time share the suite's fixed `now`, so
    /// the existing tests see equal event times and the UUID tie-break alone.
    func row(_ id: UUID, subject: String, eventTime: Date? = nil) -> AriaV2MemoryListRow {
        .init(
            memoryID: id,
            eventTime: eventTime ?? now,
            ancestryIDs: [], ancestryNames: ["Agentic Memory", "Planning"],
            eligibilityState: "current", visibilityState: "authorized",
            projection: ["subject": .string(subject)])
    }

    func service(
        provider: FakeSnapshotProvider,
        session: AriaV2MemoryListCursorSession = .init(),
        now: Date? = nil,
        authorization: AriaV2MemoryListAuthorization? = nil
    ) -> AriaV2MemoryListService {
        let instant = now ?? self.now
        return AriaV2MemoryListService(
            provider: provider, cursorSession: session, defaultEstateID: estateID,
            authorization: authorization ?? self.authorization(), now: { instant })
    }

    private func fixture(named name: String) throws -> JSONValue {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/\(name)")
            .standardizedFileURL
        return try JSONValue.parse(Data(contentsOf: url))
    }

    @Test func memoryListForeignEstateIsInvalidArgument() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "foreign-memory-list-estate")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let arguments: JSONValue = .object([
            "wing": .string("Agentic Memory"),
            "estate_id": .string("abcdefab-cdef-abcd-efab-cdefabcdefab"),
        ])
        let result = try await dispatcher.dispatch(name: "moot_memory_list", arguments: arguments)
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("invalid_argument"))
        #expect(error["message"] == .string("The requested estate is not available to this caller."))
        #expect(error["retryable"] == .bool(false))
        #expect(error["recovery"] == nil)

        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1", rows: []))
        _ = try await service(provider: provider).list(arguments: arguments)
        let calls = await provider.calls
        #expect(calls == 0, "Foreign estate admission must precede the snapshot provider")
    }

    @Test func revisionMatchesTheFrozenCrossPortVector() async throws {
        let fixture = try fixture(named: "aria_v2_memory_list_revision_vectors.json")
        let expected = try #require(fixture.objectValue?["expected_sha256"]?.stringValue)
        let canonical = try #require(fixture.objectValue?["canonical_json"]?.stringValue)
        let fixtureDigest = SHA256.hash(data: Data(canonical.utf8))
            .map { String(format: "%02x", $0) }
            .joined()
        #expect(fixtureDigest == expected)

        let parentID = UUID(uuidString: "11111111-1111-4111-8111-111111111111")!
        let wingID = UUID(uuidString: "22222222-2222-4222-8222-222222222222")!
        let first = AriaV2MemoryListRow(
            memoryID: UUID(uuidString: "10000000-0000-4000-8000-000000000000")!,
            eventTime: now,
            ancestryIDs: [parentID, wingID], ancestryNames: ["Agentic Memory", "inbox"],
            eligibilityState: "current", visibilityState: "bulk_exportable",
            projection: ["context": .null, "provenance": .string("agent"),
                         "subject": .null, "weight": .integer(7)])
        let last = AriaV2MemoryListRow(
            memoryID: UUID(uuidString: "f0000000-0000-4000-8000-000000000000")!,
            eventTime: now,
            ancestryIDs: [parentID, wingID], ancestryNames: ["Agentic Memory", "inbox"],
            eligibilityState: "current", visibilityState: "bulk_exportable",
            projection: ["context": .string("planning"), "provenance": .null,
                         "subject": .null, "weight": .integer(8)])
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "authorization-generation-7",
            rows: [last, first]))
        let result = try await service(
            provider: provider,
            authorization: .init(callerID: "caller-binding-a", contextID: "context-42", policyVersion: "policy-v3")
        ).list(arguments: .object([
            "wing": .string("Agentic Memory"), "filter": .string("missing_subject"),
        ]))
        let revision = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["revision"]?.stringValue)
        #expect(revision == expected)
    }

    @Test func listSortsUUIDBytesAndContinuesOnlyAgainstTheSameFullRevision() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [row(thirdID, subject: "third"), row(firstID, subject: "first"), row(secondID, subject: "second")]))
        let session = AriaV2MemoryListCursorSession()
        let first = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1),
        ]))
        let firstData = try #require(first.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(firstData["memories"]?.arrayValue?.first?.objectValue?["memory_id"] == .string(firstID.uuidString.lowercased()))
        #expect(firstData["has_more"] == .bool(true))
        let cursor = try #require(firstData["next_cursor"]?.stringValue)
        let revision = try #require(firstData["revision"]?.stringValue)

        let second = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(cursor),
        ]))
        let secondData = try #require(second.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(secondData["memories"]?.arrayValue?.first?.objectValue?["memory_id"] == .string(secondID.uuidString.lowercased()))
        #expect(secondData["revision"] == .string(revision))
        #expect(secondData["has_more"] == .bool(true))
        let finalCursor = try #require(secondData["next_cursor"]?.stringValue)

        let final = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(finalCursor),
        ]))
        let finalData = try #require(final.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(finalData["memories"]?.arrayValue?.first?.objectValue?["memory_id"] == .string(thirdID.uuidString.lowercased()))
        #expect(finalData["has_more"] == .bool(false))
        #expect(finalData["next_cursor"] == nil)
    }

    /// A whole-millisecond instant. `Double(ms) / 1000` is exact for these values.
    func instant(ms: Int64) -> Date {
        Date(timeIntervalSince1970: Double(ms) / 1000)
    }
}
