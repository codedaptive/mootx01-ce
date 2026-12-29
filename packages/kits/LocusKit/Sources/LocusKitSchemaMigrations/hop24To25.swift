import PersistenceKit

let hop24To25 = Migration(fromVersion: 24, toVersion: 25, operations: [
    .addColumn(table: "snapshot_registry", column: ColumnDeclaration(
        name: "physical_time", type: .int, nullable: false, defaultValue: .int(0))),
    .addColumn(table: "snapshot_registry", column: ColumnDeclaration(
        name: "logical_count", type: .int, nullable: false, defaultValue: .int(0))),
    .addColumn(table: "snapshot_registry", column: ColumnDeclaration(
        name: "node_id", type: .int, nullable: false, defaultValue: .int(0))),
])
