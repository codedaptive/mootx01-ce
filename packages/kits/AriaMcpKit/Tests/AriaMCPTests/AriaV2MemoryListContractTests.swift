import AriaMCPTestSupport
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 memory inventory failure and projection contracts")
struct AriaV2MemoryListContractTests {
    enum InventoryTrigger: String, CaseIterable, Sendable {
        case providerFailure
        case duplicateMemoryID
        case estateMismatch
    }

    @Test(arguments: InventoryTrigger.allCases)
    func memoryListRefusesInventoryUnavailableOnEachTrigger(trigger: InventoryTrigger) async throws {
        let estateID = try #require(UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"))
        let row = AriaV2MemoryListRow(
            memoryID: try #require(UUID(uuidString: "10000000-0000-4000-8000-000000000000")),
            eventTime: Date(timeIntervalSince1970: 1_700_000_000),
            ancestryIDs: [], ancestryNames: ["Agentic Memory", "inbox"],
            eligibilityState: "current", visibilityState: "bulk_exportable",
            projection: ["subject": .string("inventory sentinel")])
        let outcome: Result<AriaV2MemoryListSnapshot, ContractSnapshotProvider.Failure>
        switch trigger {
        case .providerFailure:
            outcome = .failure(.unavailable)
        case .duplicateMemoryID:
            outcome = .success(.init(estateID: estateID, authorizationGeneration: "generation-1", rows: [row, row]))
        case .estateMismatch:
            outcome = .success(.init(
                estateID: try #require(UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")),
                authorizationGeneration: "generation-1", rows: [row]))
        }
        let response = try await AriaV2MemoryListService(
            provider: ContractSnapshotProvider(outcome: outcome), cursorSession: .init(),
            defaultEstateID: estateID,
            authorization: .init(callerID: "caller", contextID: "context", policyVersion: "policy"),
            now: { Date(timeIntervalSince1970: 1_700_000_000) }
        ).list(arguments: .object(["wing": .string("Agentic Memory")]))
        #expect(response.objectValue?["isError"] == .bool(true))
        let envelope = try #require(response.objectValue?["structuredContent"]?.objectValue)
        let error = try #require(envelope["error"]?.objectValue)
        #expect(error["code"] == .string("inventory_unavailable"))
        #expect(error["message"] == .string("The complete authorized memory inventory is unavailable."))
        #expect(error["retryable"] == .bool(true))
        #expect(envelope["data"] == nil, "an incomplete inventory must not produce a page")
    }

    @Test func productionProjectionCapsUnicodeSubjectBeforePayloadAndRevision() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.open(
            storage: storage, owner: .init(ownerIdentifier: "step-four-list-projection"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "projection sentinel", channel: .typed, room: "inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", sourceType: .user,
            eventTime: now, wing: "Agentic Memory", subject: "seed"), now: now)
        let authorization = AriaV2MemoryListAuthorization(
            callerID: "caller-binding-a", contextID: "context-42", policyVersion: "policy-v3")
        let provider = AriaV2MemoryListProductionSnapshotProvider(
            kit: kit, handle: handle,
            authorizationAuthority: ContractListAuthorization(state: .init(
                estateID: handle.estateUUID, callerID: authorization.callerID,
                contextID: authorization.contextID, policyVersion: authorization.policyVersion,
                generation: "authorization-generation-7")))

        func projectedSubject(_ subject: String) async throws -> [String: JSONValue] {
            // Seed a stored legacy subject directly: the filing door's 120-character
            // limit must not make the projection's independent scalar cap unreachable.
            #expect(try await storage.rowStore.update(
                table: "drawers", values: ["subject": .text(subject)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id))) == 1)
            let snapshot = try await provider.immutableAuthorizedSnapshot(
                estateID: handle.estateUUID, wing: "Agentic Memory", room: "inbox", filter: nil,
                authorization: authorization)
            #expect(snapshot.rows.count == 1)
            return try #require(snapshot.rows.first).projection
        }

        let oversized = try await projectedSubject(String(repeating: "\u{1F642}", count: 513))
        let cappedSubject = String(repeating: "\u{1F642}", count: 512)
        #expect(oversized["subject"] == .string(cappedSubject))
        #expect(oversized["subject"]?.stringValue?.unicodeScalars.count == 512)
        let oversizedPage = try await projectionPage(oversized)
        let cappedPage = try await projectionPage(projectedSubject(cappedSubject))
        #expect(oversizedPage == cappedPage)
        let data = try #require(oversizedPage.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["memories"]?.arrayValue?.first?.objectValue?["subject"] == .string(cappedSubject))
        #expect(data["revision"] == .string("197a764c88a8d4b5e685523f7021d7ab1bbc27389249c46b5b0cc723d2d7d7a4"))
    }

    private func projectionPage(_ productionProjection: [String: JSONValue]) async throws -> JSONValue {
        // The Rust twin uses these fixed identities so its revision vector is
        // independent of the UUIDs a real estate assigns to its nodes and drawer.
        let estateID = try #require(UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"))
        let memoryID = try #require(UUID(uuidString: "10000000-0000-4000-8000-000000000000"))
        var projection = productionProjection
        projection["fetch"] = .object([
            "tool": .string("moot_memory_get"),
            "arguments": .object(["memory_id": .string(memoryID.uuidString.lowercased())]),
        ])
        let row = AriaV2MemoryListRow(
            memoryID: memoryID, eventTime: Date(timeIntervalSince1970: 1_700_000_000),
            ancestryIDs: [
                try #require(UUID(uuidString: "11111111-1111-4111-8111-111111111111")),
                try #require(UUID(uuidString: "22222222-2222-4222-8222-222222222222")),
            ],
            ancestryNames: ["Agentic Memory", "inbox"],
            eligibilityState: "current", visibilityState: "bulk_exportable", projection: projection)
        return try await AriaV2MemoryListService(
            provider: ContractSnapshotProvider(outcome: .success(.init(
                estateID: estateID, authorizationGeneration: "authorization-generation-7", rows: [row]))),
            cursorSession: .init(), defaultEstateID: estateID,
            authorization: .init(callerID: "caller-binding-a", contextID: "context-42", policyVersion: "policy-v3"),
            now: { Date(timeIntervalSince1970: 1_700_000_000) }
        ).list(arguments: .object(["wing": .string("Agentic Memory"), "room": .string("inbox")]))
    }
}

private struct ContractSnapshotProvider: AriaV2MemoryListSnapshotProvider {
    enum Failure: Error { case unavailable }
    let outcome: Result<AriaV2MemoryListSnapshot, Failure>

    func immutableAuthorizedSnapshot(
        estateID: UUID, wing: String, room: String?, filter: String?,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListSnapshot {
        try outcome.get()
    }
}

private struct ContractListAuthorization: AriaV2MemoryListAuthorizationAuthority {
    let state: AriaV2MemoryListAuthorizationState

    func authorizeMemoryList(
        estateID: UUID, authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListAuthorizationState {
        state
    }
}
