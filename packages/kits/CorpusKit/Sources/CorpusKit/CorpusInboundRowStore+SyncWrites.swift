import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusInboundRowStore {
    // MARK: Sync-tagged writes: the inbound rules

    /// Inbound sync insert: rule 1 on `chunks`, rule 2 on `corpus_erasures`
    /// (each named in any letter case, rule 5), forwarded on every other table.
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await writeSync(table: table, values) { rows, name, admitted in
            try await rows.insertSync(table: name, values: admitted)
        }
    }

    /// Inbound sync upsert: the same rules as `insertSync`. A `chunks` or
    /// `corpus_erasures` row, named in any letter case, conflicts on `id`
    /// whatever `conflictColumns` the caller passes (rule 4); every other
    /// table takes the caller's columns.
    @discardableResult
    func upsertSync(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
        // Rule 4, on `chunks` in any letter case (rule 5). Of the two ruled
        // tables only `chunks` writes through `write`, so it is the one given
        // `["id"]` here; rule 2 never calls `write` and stores an erasure row
        // through `CorpusErasureStore.merge`, which inserts only by its own `id`.
        let target = RuledTable(table) == .chunks ? ["id"] : conflictColumns
        return try await writeSync(table: table, values) { rows, name, admitted in
            try await rows.upsertSync(table: name, values: admitted, conflictColumns: target)
        }
    }

    /// Inbound tombstone: on `corpus_erasures`, in any letter case, a no-op
    /// returning 0 (rule 3). A `chunks` delete in any letter case is forwarded
    /// under `chunks` (rule 5); every other table is forwarded as named.
    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        switch RuledTable(table) {
        case .erasures?:
            return 0
        case .chunks?:
            return try await base.deleteSync(table: RuledTable.chunks.name, where: predicate)
        case nil:
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    /// Route one sync-tagged write: `chunks` and `corpus_erasures`, named in
    /// any letter case (`RuledTable`, rule 5), take their rule inside one
    /// transaction (`inTransaction`) and are written under the canonical
    /// lower-case name; every other table is written through `write` directly,
    /// under the name the caller gave. `write` receives the name to write under.
    private func writeSync(
        table: String, _ values: [String: TypedValue],
        write: @escaping @Sendable (any RowStore, String, [String: TypedValue]) async throws -> RowHandle
    ) async throws -> RowHandle {
        switch RuledTable(table) {
        case .chunks?:
            let storage = storage
            return try await inTransaction { txn in
                try await Self.writeChunk(values, rows: txn.rowStore, storage: storage) { rows, admitted in
                    try await write(rows, RuledTable.chunks.name, admitted)
                }
            }
        case .erasures?:
            let erasure = try Self.inboundErasure(values)
            let clock = try EstateHLCClock.shared(storage: storage)
            let storage = storage
            let stored = try await inTransaction { txn in
                let kinds = try await CorpusSyncEngineStateStore.initializedKinds(
                    in: txn.rowStore, storage: storage, duringInbound: true)
                let stored = try await Self.writeErasure(erasure, rows: txn.rowStore)
                let keys = try await BundleStore.coveredChunkIDs(
                    sourceID: erasure.sourceID, coveredBy: stored, rows: txn.rowStore)
                try await CorpusSyncEngineStateStore.fence(keys, kinds: kinds, in: txn)
                return stored
            }
            // The clock floor on receipt: raised to the stored stamp once the
            // write returns. Inside a caller's block that later rolls back the
            // clock stays raised; a higher clock only stamps later.
            clock.raise(atLeast: stored)
            return RowHandle(table: CorpusErasureStore.tableName,
                             key: CorpusErasureStore.erasureUUID(for: erasure.sourceID, stamp: erasure.stamp))
        case nil:
            return try await write(base, table, values)
        }
    }

    /// Run `body` with one transaction's handles: a new transaction on `owner`
    /// for a direct call, or the caller's existing transaction inside a block.
    private func inTransaction<T: Sendable>(
        _ body: @escaping @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        if let transaction { return try await body(transaction) }
        guard let owner else {
            throw StorageError.backendUnavailable(reason: "inbound sync has no transaction owner")
        }
        return try await owner.transaction(isolation: .serializable, body)
    }
}
