import PersistenceKit

let hop21To22 = Migration(fromVersion: 21, toVersion: 22, operations: [
    .addColumn(table: "kg_facts", column: .bitmap("template_bitmap")),
])
