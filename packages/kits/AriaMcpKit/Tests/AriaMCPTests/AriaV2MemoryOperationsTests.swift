// AriaV2MemoryOperationsTests.swift: typed memory operations: strict requests, filing through the typed backend, and the service fixtures.
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 typed memory operations")
struct AriaV2MemoryOperationsTests {
    let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!

    let firstID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!

    let hiddenID = UUID(uuidString: "cccccccc-cccc-4ccc-8ccc-cccccccccccc")!

    let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func fileEventTimePreservesFractionalSecondsThroughPublicDispatch() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "v2-fractional-event-time")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let cases: [(String, TimeInterval)] = [
            ("2024-10-01T08:00:00Z", 1_727_769_600),
            ("2024-10-01T08:00:00.000Z", 1_727_769_600),
            ("2024-10-01T08:00:00.125Z", 1_727_769_600.125),
            ("2024-10-01T08:00:00.125+00:00", 1_727_769_600.125),
        ]
        for (index, item) in cases.enumerated() {
            let content = "Fractional event-time source \(index)."
            let response = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                "content": .string(content), "subject": .string("Fractional timestamp \(index)"),
                "location": .string("event-time-tests"), "event_time": .string(item.0),
                "impatient": .bool(true),
            ]))
            try #require(response.objectValue?["isError"] == .bool(false))
            let wireID = try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
            let id = try #require(UUID(uuidString: wireID)).uuidString
            let drawer = try #require(try await kit.drawerById(in: handle, rowID: id))
            #expect(drawer.content == content)
            #expect(abs(drawer.eventTime.timeIntervalSince1970 - item.1) < 0.000001,
                "The public parser must preserve the supplied instant, including milliseconds.")
        }
        let countBefore = try await kit.countDrawerRows(in: handle)
        for invalid in ["2024-10-01", "2024-10-01T08:00:00.not-a-numberZ"] {
            var refused = false
            do {
                let response = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                    "content": .string("Invalid event time must not be captured."),
                    "subject": .string("Invalid date"), "location": .string("event-time-tests"),
                    "event_time": .string(invalid),
                ]))
                refused = response.objectValue?["isError"] == .bool(true)
            } catch is JSONRPCError { refused = true }
            #expect(refused)
        }
        #expect(try await kit.countDrawerRows(in: handle) == countBefore)
        try await kit.close(handle)
    }

    @Test func strictRequestsRejectUnknownConflictsAndInvalidBounds() throws {
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemorySearchRequest(arguments: .object([
                "query": .string("x"), "near": .string(firstID.uuidString),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemorySearchRequest(arguments: .object([:]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemorySearchRequest(arguments: .object([
                "query": .string("x"), "limit": .integer(501),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemoryGetRequest(arguments: .object([
                "memory_ids": .array([.string(firstID.uuidString), .string(firstID.uuidString)]),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemoryGetRequest(arguments: .object([:]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemoryGetRequest(arguments: .object([
                "memory_id": .string(firstID.uuidString),
                "memory_ids": .array([.string(firstID.uuidString)]),
            ]))
        }
    }

    @Test func fileUsesTypedBackendAndCanonicalReceipt() async throws {
        let backend = FakeMemoryBackend(records: [record(firstID)])
        let operations = service(backend: backend)
        let response = try await operations.file(arguments: .object([
            "content": .string("A durable fact."), "subject": .string("Durable fact."), "location": .string("Planning"),
        ]))
        let fileCalls = await backend.fileCalls
        #expect(fileCalls == 1)
        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(data?["memory_id"]?.stringValue == firstID.uuidString.lowercased())
        #expect(data?["fetch"] == nil)
        // moot-bridge, Mootx01-App and aria-mcp-server's PostgreSQL reopen test read the
        // minted id from this first line, so it stays byte-for-byte `filed memory <id>`.
        let text = response.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
        #expect(text?.split(separator: "\n", omittingEmptySubsequences: false).first
            == Substring("filed memory \(firstID.uuidString.lowercased())"))
    }

    @Test func filingReadbackFailureRetainsReceiptIdentityWithoutRefiling() async throws {
        let backend = FakeMemoryBackend(records: [record(firstID)], readbackRecords: [])
        let operations = service(backend: backend)
        let filed = try await operations.file(arguments: .object([
            "content": .string("retained receipt"), "subject": .string("receipt"),
            "location": .string("handoff/room"),
        ]))
        let data = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let retainedID = try #require(data["memory_id"]?.stringValue)
        #expect(data["placement"]?.objectValue?["wing"] == .string("Agentic Memory"))
        #expect(data["placement"]?.objectValue?["room"] == nil)
        #expect(data["fetch"] == nil)
        let readback = try await operations.get(arguments: .object(["memory_id": .string(retainedID)]))
        #expect(readback.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("memory_not_found"))
        #expect(await backend.fileCalls == 1)
        #expect(retainedID == firstID.uuidString.lowercased())
    }

    func service(backend: FakeMemoryBackend, ledger: FakeLedger = FakeLedger()) -> AriaV2MemoryOperations {
        AriaV2MemoryOperations(backend: backend, context: .init(
            estateID: estateID, callerID: "test", serverIdentity: "test-server",
            now: { Date(timeIntervalSince1970: 1_700_000_000) }, usageLedger: ledger),
            referenceExpansionLimits: .init(maxBytes: 8_388_608, maxRatio: 64))
    }

    func record(_ id: UUID, content: String = "Content", authorized: Bool = true) -> AriaV2MemoryRecord {
        AriaV2MemoryRecord(memoryID: id, subject: "Subject", content: content, wing: "Agentic Memory", room: "Planning", filedAt: now, eventTime: now, lineageID: id, provenance: "mcp", isAuthorized: authorized)
    }
}
