import PersistenceKit
import LocusKit

let hop22To23 = Migration(fromVersion: 22, toVersion: 23, operations: [
    .custom(sqlite: LocusKitSchema.eventTimeRepairSQL, postgresql: LocusKitSchema.eventTimeRepairSQL),
    .rebuildTable(name: "drawers"),
    .addIndex(IndexDeclaration(
        name: "idx_drawers_eventTime",
        table: "drawers",
        columns: ["eventTime"])),
])
