import PersistenceKit

let hop20To21 = Migration(fromVersion: 20, toVersion: 21, operations: [
    .addColumn(table: "kg_facts", column: .text("derivation_result_id", nullable: true)),
])
