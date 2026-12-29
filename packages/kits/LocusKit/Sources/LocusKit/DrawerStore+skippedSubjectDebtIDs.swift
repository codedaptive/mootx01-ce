import PersistenceKit

extension DrawerStore {
    func skippedSubjectDebtIDs(
        where predicate: StoragePredicate, limit: Int, returned: Set<String>
    ) async throws -> [String] {
        try await storage.rowStore.querySkipCorrupt(
            table: "drawers", where: predicate, orderBy: Self.subjectDebtOrder,
            limit: limit, offset: 0, columns: ["id"]
        ).rows.map { Self.string($0["id"]) }.filter { !returned.contains($0) }
    }
}
