import PersistenceKit

extension DrawerStore {
    static func decodeDrawerRowsCollectingCorrupt(
        _ rows: [StorageRow]
    ) throws -> (drawers: [Drawer], corruptIDs: [String]) {
        var drawers = [Drawer]()
        drawers.reserveCapacity(rows.count)
        var corruptIDs = [String]()
        for row in rows {
            do {
                drawers.append(try drawerFromRow(row))
            } catch LocusKitError.corruptStoredValue {
                corruptIDs.append(string(row["id"]))
            }
        }
        return (drawers, corruptIDs)
    }
}
