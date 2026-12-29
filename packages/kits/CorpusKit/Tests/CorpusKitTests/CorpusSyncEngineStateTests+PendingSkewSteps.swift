import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    /// Holds the pending entries the matrix checks, all through the public enqueue. Each covered
    /// key gets an older version (enqueued twice, a re-delivery), a later and a latest version, and
    /// an entry of another table with the same key. The later version's row key is relabelled to
    /// lowercase. Each unaffected key gets one later entry.
    func holdCoveredEntries(
        covered: Set<UUID>, unaffected: Set<UUID>, sideTable: String, on storage: any Storage
    ) async throws {
        for key in covered {
            let older = heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.older, schemaVersion: 2)
            try await PendingSkewQueue.enqueue(older, to: storage, sideTable: sideTable, now: tExpunge)
            try await PendingSkewQueue.enqueue(older, to: storage, sideTable: sideTable, now: tExpunge)
            let later = heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.later, schemaVersion: 3)
            try await PendingSkewQueue.enqueue(later, to: storage, sideTable: sideTable, now: tExpunge)
            try await PendingSkewQueue.enqueue(
                heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.latest, schemaVersion: 4),
                to: storage, sideTable: sideTable, now: tExpunge)
            try await PendingSkewQueue.enqueue(
                heldRecord(table: "other_items", rowKey: key, millis: PendingSkewClock.later, schemaVersion: 3),
                to: storage, sideTable: sideTable, now: tExpunge)
            try await relabelRowKey(of: later, to: key.uuidString.lowercased(), sideTable: sideTable, on: storage)
        }
        for key in unaffected {
            try await PendingSkewQueue.enqueue(
                heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.later, schemaVersion: 3),
                to: storage, sideTable: sideTable, now: tExpunge)
        }
    }

    /// The chunk keys of `sourceS` that `covered` does not name: the re-add. When `sideTable` is
    /// given, each re-add key gets one held entry at the latest physical time.
    func holdReAdd(on storage: any Storage, covered: Set<UUID>, sideTable: String?) async throws -> Set<UUID> {
        let reAdd = try await chunkIDs(storage, source: sourceS).subtracting(covered)
        guard let sideTable else { return reAdd }
        for key in reAdd {
            try await PendingSkewQueue.enqueue(
                heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.latest, schemaVersion: 3),
                to: storage, sideTable: sideTable, now: tReingest)
        }
        return reAdd
    }

    /// One outbound entry for `key` through the public Federation outbox, the owner's own write.
    func appendOutbound(_ key: UUID, to storage: any Storage) async throws {
        let record = heldRecord(table: "chunks", rowKey: key, millis: PendingSkewClock.older, schemaVersion: 2)
        let payload = try JSONEncoder().encode(record)
        let entry = FedOutboxEntry(
            id: UUID(), tableName: "chunks", rowKey: key.uuidString,
            hlcWireBytes: Data(HLC(physicalTime: PendingSkewClock.older, logicalCount: 0, nodeID: 1).wireBytes),
            payload: payload,
            enqueuedAt: ISO8601DateFormatter().string(from: tIngest))
        try await FedOutboxStore.append(entry: entry, to: storage, table: FederationSyncEngine.outboxTable)
    }

    /// Applies the erasure of `sourceS` through `path`: the local expunge, or the sender's erasure
    /// row through the named inbound write.
    func applyErasure(
        _ path: PendingSkewPath, corpus: Corpus, seam: CorpusInboundSyncStorage, erasure: [String: TypedValue]
    ) async throws {
        switch path {
        case .localExpunge:
            try await corpus.expunge(sourceID: sourceS, now: tExpunge)
        case .receiveInsert:
            _ = try await seam.rowStore.insertSync(table: CorpusErasureStore.tableName, values: erasure)
        case .receiveUpsert:
            _ = try await seam.rowStore.upsertSync(
                table: CorpusErasureStore.tableName, values: erasure, conflictColumns: ["id"])
        case .receiveCallerTransaction:
            try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                _ = try await txn.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: erasure, conflictColumns: ["id"])
            }
        }
    }

    /// A caller-owned block that receives the sender's erasure, checks inside its own transaction
    /// that the covered entries are already retired, then fails.
    func receiveThenAbort(
        seam: CorpusInboundSyncStorage, erasure: [String: TypedValue], covered: Set<UUID>, sideTable: String
    ) async throws {
        try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            _ = try await txn.rowStore.upsertSync(
                table: CorpusErasureStore.tableName, values: erasure, conflictColumns: ["id"])
            let inside = try await heldEntries(txn.rowStore, sideTable: sideTable, table: "chunks", rowKeys: covered)
            #expect(inside.isEmpty, "the covered entries were still held inside the erasure's transaction (\(inside.count))")
            throw PendingSkewAbort()
        }
    }

    /// The durable tables a failed erasure must leave unchanged, each as sorted row snapshots.
    func durableSnapshot(_ storage: any Storage, sideTable: String) async throws -> [String: [[String]]] {
        var snapshot: [String: [[String]]] = [:]
        for table in ["chunks", "corpus_metadata", CorpusErasureStore.tableName,
                      FederationSyncEngine.outboxTable, FederationSyncEngine.outboundFenceTable, sideTable] {
            snapshot[table] = try await tableSnapshot(storage, table: table)
        }
        return snapshot
    }

    /// The text values in the first immediate `in` child of an `and`, ignoring other values and clauses.
    func boundSpellings(_ predicate: StoragePredicate) -> [String]? {
        guard case let .and(parts) = predicate else { return nil }
        for part in parts {
            guard case let .in(_, values) = part else { continue }
            return values.compactMap { value -> String? in
                guard case let .text(text) = value else { return nil }
                return text
            }
        }
        return nil
    }

    /// True when an `and` contains an equality with text value `table`; the column is not checked.
    func namesTable(_ predicate: StoragePredicate, _ table: String) -> Bool {
        guard case let .and(parts) = predicate else { return false }
        return parts.contains { part in
            guard case let .eq(_, .text(name)) = part else { return false }
            return name == table
        }
    }
}
