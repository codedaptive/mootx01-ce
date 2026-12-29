import PersistenceKit

public extension Estate {
    func liveContainerCounts() async throws -> [String: Int] {
        var counts: [String: Int] = [:]
        for group in try await store.storage.rowStore.countGrouped(
            table: "drawers",
            groupBy: .column("parent_node_id"),
            where: .isNull(Column(table: "drawers", name: "tombstonedAt"))
        ) {
            guard let stored = group.key else { continue }
            counts[Self.containerCountKey(stored), default: 0] += group.count
        }
        return counts.filter { $0.value != 0 }
    }

    private static func containerCountKey(_ stored: String) -> String {
        let key = LocusID.key(stored)
        return LocusID.spellings(key).contains(stored) ? key : stored
    }
}
