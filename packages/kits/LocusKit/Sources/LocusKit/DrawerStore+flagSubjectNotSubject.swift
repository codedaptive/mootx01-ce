import PersistenceKit

extension DrawerStore {
    func flagSubjectNotSubject(
        ids: [String], where debt: StoragePredicate
    ) async throws -> (flagged: Int, healthyIDs: [String]) {
        guard !ids.isEmpty else { return (0, []) }
        return try await storage.transaction(isolation: .serializable) { txn in
            var flagged = 0
            var healthyIDs = [String]()
            for id in ids {
                let rowPredicate = StoragePredicate.and([
                    .eq(Column(table: "drawers", name: "id"), .text(id)), // id-binding: stored-row key
                    debt,
                ])
                switch try await Self.storedRowIsUndecodable(where: rowPredicate, rows: txn.rowStore) {
                case true?: break
                case false?: healthyIDs.append(id); continue
                case nil: continue
                }
                guard let row = try await txn.rowStore.querySkipCorrupt(
                        table: "drawers", where: rowPredicate, orderBy: [], limit: 1, offset: nil,
                        columns: ["id", "operationalBitmap"]).rows.first else { continue }
                let current = Self.int64(row["operationalBitmap"])
                flagged += try await txn.rowStore.update(
                    table: "drawers",
                    values: ["operationalBitmap": .bitmap(current | DrawerFeatureFlags.subjectNotSubject.rawValue)],
                    where: rowPredicate)
            }
            return (flagged, healthyIDs)
        }
    }
}
