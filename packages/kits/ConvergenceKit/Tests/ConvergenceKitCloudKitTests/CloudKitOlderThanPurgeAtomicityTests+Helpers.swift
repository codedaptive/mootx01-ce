// CloudKitOlderThanPurgeAtomicityTests helpers: storage, engine, outbox seeding and reads, held-record count, snapshots and fault matching.

import Foundation
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

extension CloudKitOlderThanPurgeAtomicityTests {

    // MARK: - Helpers

    func makeStorage() async throws -> OlderThanPurgeFaultStorage {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(
            kitID: OlderThanPurgeFixture.kitID, version: 1,
            tables: [TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])],
            indices: [], migrations: []))
        let storage = OlderThanPurgeFaultStorage(base: raw)
        try await CKSideSchema.ensure(storage: storage)
        return storage
    }

    /// An enabled engine on the shared fake. Its automatic drain is detached,
    /// so a background push cannot send the seeded entries mid-test.
    func makeEngine(cloud: CloudZoneFake, storage: any Storage,
                            schemaVersion: Int) async throws -> CloudKitSyncEngine {
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: OlderThanPurgeFixture.manifest(schemaVersion: schemaVersion),
                                storage: storage)
        await engine.stateActor.detachDrainDebouncer()
        return engine
    }

    /// Adds a pending local write for `(table, rowKey)` at `time`, through the append path.
    func seedOutboxEntry(_ storage: any Storage, table: String = "items",
                                 rowKey: UUID, time: Int64) async throws {
        try await OutboxStore.append(entry: OutboxEntry(
            id: UUID(), tableName: table, rowKey: rowKey.uuidString, event: .update, valuesData: nil,
            hlcWireBytes: Data(OlderThanPurgeTime.hlc(time).wireBytes),
            enqueuedAt: "2026-11-03T00:00:00Z"), to: storage)
    }

    /// Writes an outbox row directly, bypassing the coalescing append, so one
    /// `(table, row key)` can hold more than one candidate. Columns mirror `OutboxStore`'s insert.
    func seedRawOutboxRow(_ storage: any Storage, rowKey: UUID, time: Int64) async throws {
        _ = try await storage.rowStore.insert(table: CKSideSchema.outboxTable, values: [
            "id": .uuid(UUID()),
            "table_name": .text("items"),
            "row_key": .text(rowKey.uuidString),
            "event": .text(SyncEventKind.update.rawValue),
            "hlc_wire": .blob(Data(OlderThanPurgeTime.hlc(time).wireBytes)),
            "enqueued_at": .text("2026-11-03T00:00:00Z"),
            "retry_count": .int(0),
            "is_parked": .int(0),
        ])
    }

    /// Outbox entries (active only) for `(table, rowKey)`. Reads through `readBatch`, which
    /// issues no two-clause query, so an armed fault never reaches the assertion itself.
    func outboxCount(_ storage: any Storage, table: String = "items", rowKey: UUID) async throws -> Int {
        try await OutboxStore.readBatch(from: storage, limit: Int.max)
            .filter { $0.tableName == table && $0.rowKey == rowKey.uuidString }
            .count
    }

    func heldCount(_ storage: any Storage) async throws -> Int {
        try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
    }

    /// The `note` of the `items` row for `rowKey`, or nil when there is no row.
    func note(_ storage: any Storage, _ rowKey: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowKey)))
        guard case .text(let text)? = rows.first?["note"] else { return nil }
        return text
    }

    /// Every row of the apply's tables, as sorted text, so a rollback is compared as a whole.
    func snapshot(_ storage: any Storage) async throws -> [String: [String]] {
        var result: [String: [String]] = [:]
        for table in ["items", CKSideSchema.syncMetaTable, CKSideSchema.syncMetaColsTable, CKSideSchema.outboxTable] {
            let rows = try await storage.rowStore.query(table: table, where: nil)
            result[table] = rows
                .map { row in row.values.map { "\($0.key)=\($0.value)" }.sorted().joined(separator: "|") }
                .sorted()
        }
        return result
    }

    /// Whether `error` is the scripted fault for `mode`, exactly.
    func matchesFault(_ error: any Error, _ mode: OlderThanPurgeMode) -> Bool {
        switch mode {
        case .queryError:
            return error as? OlderThanPurgeFault == OlderThanPurgeFault(operation: .query)
        case .deleteError:
            return error as? OlderThanPurgeFault == OlderThanPurgeFault(operation: .delete)
        case .deleteConstraint:
            let expected = StorageError.constraintViolation(detail: OlderThanPurgeFaults.constraintDetail)
            return (error as? StorageError) == expected
        }
    }

    /// Accepts the exact scripted fault or a purge marker containing it. Also accepts
    /// any `SyncError.transportFailure`; that branch checks classification only,
    /// not whether the transport failure originated in the scripted purge.
    func isPurgeFailure(_ error: any Error, _ mode: OlderThanPurgeMode) -> Bool {
        if matchesFault(error, mode) { return true }
        if case .transportFailure? = error as? SyncError { return true }
        if let purge = error as? CloudKitInboundPurgeFailure { return matchesFault(purge.underlyingError, mode) }
        return false
    }
}
