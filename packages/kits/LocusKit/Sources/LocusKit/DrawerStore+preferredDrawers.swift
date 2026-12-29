import Foundation
import PersistenceKit

extension DrawerStore {
    func preferredDrawers(ids: [String]) async throws -> [Data: Result<Drawer, any Error>] {
        let rows = try await storage.rowStore.queryIn(
            table: "drawers", column: Column(table: "drawers", name: "id"),
            values: LocusID.spellings(ids).map { .text($0) })
        var drawers: [Data: Result<Drawer, any Error>] = [:]
        for id in ids {
            guard let row = LocusID.preferredRow(rows, id: id) else { continue }
            drawers[Data(id.utf8)] = Result { try Self.drawerFromRow(row) }
        }
        return drawers
    }
}
