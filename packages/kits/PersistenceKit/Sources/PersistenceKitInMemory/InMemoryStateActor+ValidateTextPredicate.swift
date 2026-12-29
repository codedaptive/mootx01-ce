import PersistenceKit

extension InMemoryStateActor {
    func validateTextPredicate(table: String, predicate: StoragePredicate?) throws {
        let declaration = state.tables[table]?.declaration
        try validateTextPredicateColumns(table: table, predicate: predicate) {
            declaredColumnType(schema: declaration, columnName: $0)
        }
    }
}
