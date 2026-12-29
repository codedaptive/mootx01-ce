import PersistenceKit
import Synchronization

extension VectorStore {

    func _deleteRowsWithCredit(where predicate: StoragePredicate) async throws {
        guard commitObservation != nil else {
            _ = try await storage.rowStore.delete(table: "vectors", where: predicate)
            return
        }
        let keys = try await _creditDeletes(where: predicate, in: storage.rowStore)
        var creditsMatch = false
        defer {
            if !creditsMatch {
                for key in keys { _ = _consumeDeleteCredit(key) }
            }
        }
        creditsMatch = try await storage.rowStore.delete(table: "vectors", where: predicate) == keys.count
    }

    func _deleteRowsWithCredit(at positions: Set<VectorExactKey>) async throws {
        let observed = commitObservation != nil
        let credited = Mutex<[RowKey]>([])
        var creditsMatch = false
        defer {
            if !creditsMatch {
                for key in credited.withLock({ $0 }) { _ = _consumeDeleteCredit(key) }
            }
        }
        let deleted = try await storage.transaction { [residentRevision] txn -> Int in
            var deleted = 0
            for position in positions {
                let predicate = StoragePredicate.and([
                    .eq(Column(table: "vectors", name: "item_id"), .text(position.itemID)),
                    .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(position.vectorIndex))),
                    .eq(Column(table: "vectors", name: "model_id"), .text(position.modelID))
                ])
                if observed {
                    let keys = try await self._creditDeletes(where: predicate, in: txn.rowStore)
                    credited.withLock { $0 += keys }
                }
                deleted += try await txn.rowStore.delete(table: "vectors", where: predicate)
                residentRevision.bump()
            }
            return deleted
        }
        creditsMatch = deleted == credited.withLock { $0.count }
    }

    private func _creditDeletes(where predicate: StoragePredicate, in rows: any RowStore) async throws -> [RowKey] {
        let keys = try await rows.query(
            table: "vectors", where: predicate, orderBy: [], limit: nil, offset: nil, columns: ["id"]
        ).compactMap { row -> RowKey? in
            guard case let .uuid(key)? = row["id"] else { return nil }
            return key
        }
        for key in keys { locallyDeletedKeys[key, default: 0] += 1 }
        return keys
    }
}
