// ForeignWriteGateStorageFixtures.swift
// ForeignWriteGateTests setup: the schema, storages, rows, queue wait and held transaction.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension ForeignWriteGateTests {

    static let schema = SchemaDeclaration(
        kitID: "ForeignWriteGate",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    /// A fresh opened storage and, for SQLite, the scratch directory its file
    /// lives in (nil for InMemory). The `.persistenceScratchDirectory` trait removes it.
    func makeStorage(_ backend: GateBackend) async throws -> (any Storage, URL?) {
        switch backend {
        case .sqlite:
            let dir = try PersistenceScratchDirectory.directory("foreign-write-gate")
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("gate.sqlite"), busyTimeout: 5)))
            try await storage.open(schema: Self.schema)
            return (storage, dir)
        case .inMemory:
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await storage.open(schema: Self.schema)
            return (storage, nil)
        }
    }

    func row(_ id: UUID, _ val: String) -> [String: TypedValue] {
        ["id": .uuid(id), "val": .text(val)]
    }

    func val(_ storage: any Storage, _ id: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id)), orderBy: [], limit: 1, offset: nil)
        guard case .text(let s)? = rows.first?["val"] else { return nil }
        return s
    }

    func auditEvent() -> AuditEvent {
        AuditEvent(estateUuid: UUID(), rowId: UUID(),
            hlc: HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 7),
            verb: "store", beforeBitmaps: nil, afterBitmaps: (1, 2, 3),
            beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 1, qidPointer: 2), actor: "foreign-writer")
    }

    /// Wait for writes or transaction openers to park behind the holder. SQLite
    /// counts these queues separately; InMemory uses one admission queue.
    func awaitWaitingWrites(
        _ storage: any Storage, _ backend: GateBackend, _ n: Int, transaction: Bool = false
    ) async {
        let deadline = ContinuousClock.now + .seconds(10)
        while true {
            let count: Int
            switch backend {
            case .sqlite:
                guard let sqlite = storage as? SQLiteStorage else { return }
                if transaction { count = await sqlite.gateWaiterCount() }
                else { count = await sqlite.waitingWriteCount() }
            case .inMemory: count = await (storage as! InMemoryStorage).waiterCount()
            }
            if count == n { return }
            if ContinuousClock.now >= deadline {
                Issue.record("\(backend) write queue did not reach \(n) waiter(s) within 10 s")
                return
            }
            await Task.yield()
        }
    }

    /// Task A: a transaction that writes `aID`, reports it is open, holds
    /// until released, then fails or commits.
    func heldTransaction(_ storage: any Storage, aID: UUID, opened: Signal, release: Signal,
                                 fail: Bool) -> Task<Void, any Error> {
        Task {
            do {
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(aID), "val": .text("a")])
                    await opened.fire()
                    await release.wait()
                    if fail { throw InjectedFailure() }
                }
            } catch {
                await opened.fire()
                throw error
            }
        }
    }
}
