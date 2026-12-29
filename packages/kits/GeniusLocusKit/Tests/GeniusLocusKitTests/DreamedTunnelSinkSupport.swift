import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import GeniusLocusKit

/// Shared setup for the R-284 dream-sink suites (`DreamedTunnel*Tests`): an
/// opened in-memory estate, captured drawers, gated candidates, and the reads
/// the suites assert on. A suite adopts `DreamedTunnelSinkSuite` to use them.
protocol DreamedTunnelSinkSuite {}

extension DreamedTunnelSinkSuite {

    static var now: Date { Date(timeIntervalSince1970: 1_773_500_966) }

    func openEstate(storage supplied: (any Storage)? = nil) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-dream-sink")
        let storage = supplied ?? InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.now)
        return (kit, handle, try await kit.estate(for: handle))
    }

    func drawer(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ body: String) async throws -> String {
        try await kit.capture(handle, CaptureFrame(
            content: body, channel: .typed, room: "dream-room",
            latticeAnchor: .udc("000"), addedBy: "dream-sink-tests",
            embeddingModelID: "test-model-v1"), now: Self.now).id
    }

    func gated(_ a: String, _ b: String, id: UUID = UUID()) -> DreamedTunnelCandidate {
        DreamedTunnelCandidate(sourceDrawerID: a, targetDrawerID: b, gate: .passed, newTunnelID: id)
    }

    /// Count up to 100,000 estate audit events, read in HLC order.
    func auditCount(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Int {
        try await kit.auditEvents(handle, after: nil, limit: 100_000).count
    }

    func tunnels(for a: String, _ b: String, in estate: LocusKit.Estate) async throws -> [Tunnel] {
        try await estate.allTunnels().filter {
            Set([$0.sourceDrawerId, $0.targetDrawerId]) == Set([a, b])
        }
    }
}

// Storage fakes the audit-failure suite (`DreamedTunnelAuditFailureTests`) uses:
// a storage whose audit appends throw `AuditRefusal` once armed.
enum AuditRefusal: Error {
    case append
}

actor AuditFaults {
    private(set) var armed = false
    func arm() { armed = true }
}

struct RefusingAuditLog: AuditLog {
    let inner: any AuditLog
    let faults: AuditFaults

    func append(_ event: AuditEvent) async throws {
        if await faults.armed { throw AuditRefusal.append }
        try await inner.append(event)
    }

    func appendBatch(_ events: [AuditEvent]) async throws {
        if await faults.armed { throw AuditRefusal.append }
        try await inner.appendBatch(events)
    }

    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await inner.iterate(after: after, rowID: rowID, limit: limit)
    }

    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await inner.eventsForRow(rowID)
    }

    func count() async throws -> Int { try await inner.count() }
}

struct RefusingAuditTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let faults: AuditFaults
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { RefusingAuditLog(inner: inner.auditLog, faults: faults) }
}

final class RefusingAuditStorage: Storage {
    let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let faults = AuditFaults()
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { RefusingAuditLog(inner: inner.auditLog, faults: faults) }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { inner.datasetStore } }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { txn in
            try await block(RefusingAuditTransaction(inner: txn, faults: self.faults))
        }
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
