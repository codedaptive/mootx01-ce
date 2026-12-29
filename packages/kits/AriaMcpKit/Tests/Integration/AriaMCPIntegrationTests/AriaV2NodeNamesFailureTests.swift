import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

// The direct nodes/id IN query is the placement name lookup. Transactional
// reads are not faulted, so a successful capture can commit before this read.
private final class NodeNameFault: @unchecked Sendable {
    private let lock = NSLock()
    private var armed = false
    private var count = 0
    private var minimumDrawers = 0
    private var remainingNameReads = 0

    func arm(minimumDrawers: Int = 0, skipNameReads: Int = 0) {
        lock.lock()
        self.minimumDrawers = minimumDrawers
        remainingNameReads = skipNameReads
        armed = true
        lock.unlock()
    }
    var requiredDrawers: Int { lock.lock(); defer { lock.unlock() }; return minimumDrawers }
    var fired: Int { lock.lock(); defer { lock.unlock() }; return count }

    func check(table: String, predicate: StoragePredicate?) throws {
        guard table == "nodes", case .in(let column, _)? = predicate, column.name == "id" else { return }
        lock.lock()
        defer { lock.unlock() }
        guard armed else { return }
        if remainingNameReads > 0 {
            remainingNameReads -= 1
            return
        }
        count += 1
        throw StorageError.backendUnavailable(reason: "injected node-name read failure")
    }
}

private struct NodeNameFaultRows: RowStore {
    let inner: any RowStore
    let fault: NodeNameFault

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        if table == "nodes", try await inner.count(table: "drawers", where: nil) >= fault.requiredDrawers {
            try fault.check(table: table, predicate: predicate)
        }
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        if table == "nodes", try await inner.count(table: "drawers", where: nil) >= fault.requiredDrawers {
            try fault.check(table: table, predicate: predicate)
        }
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        if table == "nodes", try await inner.count(table: "drawers", where: nil) >= fault.requiredDrawers {
            try fault.check(table: table, predicate: predicate)
        }
        return try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}

private struct NodeNameFaultStorage: Storage {
    let inner: any Storage
    let fault: NodeNameFault
    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { NodeNameFaultRows(inner: inner.rowStore, fault: fault) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

@Suite("Node-name read failure refusals")
struct AriaV2NodeNamesFailureTests {
    private func fixture(wing: String = "memories") async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher, NodeNameFault, Drawer) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "node-name-failure-test")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let fault = NodeNameFault()
        let handle = try await kit.open(storage: NodeNameFaultStorage(inner: storage, fault: fault), owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let drawer = try await kit.capture(handle, CaptureFrame(content: "Seed memory", channel: .typed, room: "alpha", latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test", wing: wing), now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle), fault, drawer)
    }

    private func expectRefusal(_ response: JSONValue, message: String, retryable: Bool) throws {
        let root = try #require(response.objectValue)
        #expect(root["isError"] == .bool(true))
        let error = try #require(root["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("estate_unavailable"))
        #expect(error["message"] == .string(message))
        #expect(error["retryable"] == .bool(retryable))
        #expect(error["recovery"] == nil)
    }

    private func comparisonFixture() async throws -> (GeniusLocusKit, EstateHandle, EstateHandle, ToolDispatcher, NodeNameFault) {
        let (kit, handle, dispatcher, fault, _) = try await fixture(wing: "W")
        let owner = OwnerCredentials(ownerIdentifier: "node-name-peer")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let peer = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.capture(peer, CaptureFrame(content: "Peer memory", channel: .typed, room: "beta", latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test", wing: "W"), now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle, peer, dispatcher.registering(peer), fault)
    }

    private func expectLensUnavailable(_ response: JSONValue) throws {
        let root = try #require(response.objectValue)
        #expect(root["isError"] == .bool(true))
        let error = try #require(root["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("lens_unavailable"))
        #expect(error["message"] == .string("The requested lens operation is unavailable in the selected estate."))
        #expect(error["retryable"] == .bool(false))
        #expect(error["recovery"] == nil)
    }

    @Test func divergenceNodeNameReadFailureIsLensUnavailable() async throws {
        let (kit, handle, peer, dispatcher, fault) = try await comparisonFixture()
        fault.arm()
        let response = try await dispatcher.dispatch(name: "moot_lens_divergence", arguments: .object([
            "comparison_estate_id": .string(peer.estateUUID.uuidString)
        ]))
        #expect(fault.fired >= 1)
        try expectLensUnavailable(response)
        try await kit.close(peer)
        try await kit.close(handle)
    }

    @Test func divergenceRecallFailureIsLensUnavailable() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let (kit, handle, peer, dispatcher, _) = try await comparisonFixture()
        try await kit.close(peer)
        await #expect(throws: (any Error).self) {
            try await kit.recall(peer, RecallFrame(filterChain: []), now: now)
        }
        let response = try await dispatcher.dispatch(name: "moot_lens_divergence", arguments: .object([
            "comparison_estate_id": .string(peer.estateUUID.uuidString)
        ]))
        try expectLensUnavailable(response)
        try await kit.close(handle)
    }

    @Test func overlapRecallFailureIsLensUnavailable() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let (kit, handle, peer, dispatcher, _) = try await comparisonFixture()
        try await kit.close(peer)
        await #expect(throws: (any Error).self) {
            try await kit.recall(peer, RecallFrame(filterChain: []), now: now)
        }
        let response = try await dispatcher.dispatch(name: "moot_lens_overlap", arguments: .object([
            "comparison_estate_id": .string(peer.estateUUID.uuidString)
        ]))
        try expectLensUnavailable(response)
        try await kit.close(handle)
    }

    @Test func divergenceOfDisjointRoomsIsPositive() async throws {
        let (kit, handle, peer, dispatcher, _) = try await comparisonFixture()
        let response = try await dispatcher.dispatch(name: "moot_lens_divergence", arguments: .object([
            "comparison_estate_id": .string(peer.estateUUID.uuidString)
        ]))
        let root = try #require(response.objectValue)
        #expect(root["isError"] == .bool(false))
        let value = try #require(root["structuredContent"]?.objectValue?["data"]?.objectValue?["divergence"]?.objectValue?["jensenShannon"])
        guard case .double(let divergence) = value else {
            Issue.record("Expected a numeric Jensen-Shannon divergence")
            return
        }
        #expect(divergence > 0)
        try await kit.close(peer)
        try await kit.close(handle)
    }

    @Test func memoryGetPlacementReadFailureIsEstateUnavailable() async throws {
        let (kit, handle, dispatcher, fault, drawer) = try await fixture()
        fault.arm()
        let response = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object(["memory_id": .string(drawer.id)]))
        #expect(fault.fired == 1)
        try expectRefusal(response, message: "The memory's placement is unavailable in the selected estate.", retryable: false)
        try await kit.close(handle)
    }

    @Test func fileMemoryPlacementReadFailureIsEstateUnavailable() async throws {
        let (kit, handle, dispatcher, fault, _) = try await fixture()
        // Capture resolves the room and wing for its fingerprint first; the
        // following nodes read belongs to ARIA's placement projection.
        fault.arm(minimumDrawers: 2, skipNameReads: 2)
        let response = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string("A newly filed memory"), "subject": .string("New memory"),
            "location": .string("alpha"), "wing": .string("memories")
        ]))
        #expect(fault.fired == 1)
        let drawers = try await kit.allDrawers(in: handle)
        #expect(drawers.contains { $0.content == "A newly filed memory" })
        try expectRefusal(response, message: "The memory's placement is unavailable in the selected estate.", retryable: false)
        try await kit.close(handle)
    }

    @Test func moveMemoryWithoutWingPlacementReadFailureIsMutationUnavailable() async throws {
        let (kit, handle, _, fault, drawer) = try await fixture()
        let provider = await FirstPartyInProcessProvider(estateSession: FirstPartyProviderEstateSession(kit: kit, handle: handle))
        fault.arm(skipNameReads: 0)
        let response = try await provider.callTool(
            name: "moot_move_memory",
            arguments: .object(["id": .string(drawer.id), "location": .string("new room")]),
            compatibility: FirstPartyInProcessProvider.compatibility)
        #expect(fault.fired == 1)
        let root = try #require(response.objectValue)
        #expect(root["isError"] == .bool(true))
        let error = try #require(root["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("mutation_unavailable"))
        #expect(error["retryable"] == .bool(false))
        #expect(error["message"] == .string("The requested mutation is unavailable in the selected estate."))
        try await kit.close(handle)
    }

    @Test func estateMapNodeNameReadFailureIsEstateUnavailable() async throws {
        let (kit, handle, dispatcher, fault, _) = try await fixture()
        fault.arm()
        let response = try await dispatcher.dispatch(name: "moot_estate_map", arguments: .object([:]))
        #expect(fault.fired == 1)
        try expectRefusal(response, message: "The selected estate could not complete estate map.", retryable: true)
        try await kit.close(handle)
    }
}
