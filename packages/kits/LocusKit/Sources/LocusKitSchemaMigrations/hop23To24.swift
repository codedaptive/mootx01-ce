import PersistenceKit

let hop23To24 = Migration(fromVersion: 23, toVersion: 24, operations: [
    .dropIndex(name: "idx_drawers_span_debt"),
    .dropIndex(name: "idx_kg_facts_vector_debt"),
    .dropIndex(name: "idx_kg_facts_vector_holders"),
])
