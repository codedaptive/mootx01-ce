// FedDropByKeyTests+Skew.swift: drop-by-key tests of the _fed_pending_skew drop.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FedDropByKeyTests {

    // MARK: _fed_pending_skew

    @Test("skew: every held record of the given keys is dropped, and nothing else")
    func skewDropByKeyDropsOnlyTheGivenKeys() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID()
        try await hold(storage, table: "items", rowKey: k1, time: 1_000)
        try await hold(storage, table: "items", rowKey: k1, time: 2_000)
        try await hold(storage, table: "items", rowKey: k2)
        try await hold(storage, table: "other", rowKey: k1)
        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable).count == 4,
                "precondition: the two K1 holds are distinct entries")

        let dropped = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [k1], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
        }

        #expect(dropped == 2)
        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable)
                == ["items/\(k2.uuidString)", "other/\(k1.uuidString)"].sorted())
    }

    @Test("skew: a rolled-back transaction keeps the held records")
    func skewDropByKeyRollbackKeepsHeld() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)

        do {
            try await storage.transaction { txn in
                let dropped = try await PendingSkewQueue.deleteEntries(
                    tableName: "items", rowKeys: [k1], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
                #expect(dropped == 1, "the drop runs inside the block before the rollback")
                throw ForcedRollback()
            }
            Issue.record("the transaction block was expected to throw")
        } catch is ForcedRollback {}

        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable) == ["items/\(k1.uuidString)"])
    }

    @Test("skew: unknown keys drop nothing, and an empty key list touches no storage")
    func skewDropByKeyUnknownKeysDropZero() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)

        let unknown = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [UUID()], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
        }
        #expect(unknown == 0)

        let probe = RowOpProbeStorage(base: storage)
        let empty = try await probe.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
        }
        #expect(empty == 0)
        #expect(probe.log.calls.isEmpty, "an empty key list reaches no row operation: \(probe.log.calls)")

        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable) == ["items/\(k1.uuidString)"])
    }

    @Test("skew: a row key stored in the lowercase spelling matches")
    func skewDropByKeyMatchesEitherSpelling() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        // Planted directly: enqueue writes the uppercase spelling, the Rust port the lowercase.
        _ = try await storage.rowStore.upsertSync(
            table: FederationSyncEngine.pendingSkewTable,
            values: [
                "id":             .uuid(UUID()),
                "table_name":     .text("items"),
                "row_key":        .text(k1.uuidString.lowercased()),
                "schema_version": .int(2),
                "received_at":    .text("2026-01-01T00:00:00Z"),
                "payload":        .blob(Data("{}".utf8)),
            ],
            conflictColumns: ["id"]
        )

        let dropped = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [k1], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
        }

        #expect(dropped == 1)
        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable).isEmpty)
    }

    @Test("skew: a storage error reaches the caller unchanged")
    func skewDropByKeyStorageErrorPropagates() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)
        let probe = RowOpProbeStorage(
            base: storage, refusing: [.init(table: FederationSyncEngine.pendingSkewTable, op: .deleteSync)])

        do {
            _ = try await probe.transaction { txn in
                try await PendingSkewQueue.deleteEntries(
                    tableName: "items", rowKeys: [k1], in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
            }
            Issue.record("deleteEntries was expected to throw the probe's refusal")
        } catch let error as StorageError {
            #expect(isProbeInvalidQuery(error), "expected the probe's invalidQuery refusal, got \(error)")
        }
        #expect(try await pairs(storage, in: FederationSyncEngine.pendingSkewTable) == ["items/\(k1.uuidString)"])
    }
}
