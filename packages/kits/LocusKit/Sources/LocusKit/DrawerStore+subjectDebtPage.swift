import PersistenceKit

extension DrawerStore {
    func subjectDebtPage(
        where predicate: StoragePredicate, limit: Int
    ) async throws -> (drawers: [Drawer], undecodableIDs: [String], rowsSeen: Int) {
        let page = try await storage.rowStore.querySkipCorrupt(
            table: "drawers", where: predicate, orderBy: Self.subjectDebtOrder,
            limit: limit, offset: 0, columns: nil
        )
        let decoded = try Self.decodeDrawerRowsCollectingCorrupt(page.rows)
        let rowsSeen = page.rows.count + page.skipped
        guard page.skipped > 0 else { return (decoded.drawers, decoded.corruptIDs, rowsSeen) }
        let skippedIDs = try await skippedSubjectDebtIDs(
            where: predicate, limit: limit,
            returned: Set(page.rows.map { Self.string($0["id"]) }))
        return (decoded.drawers, decoded.corruptIDs + skippedIDs, rowsSeen)
    }
}
