import PersistenceKit

extension SQLiteBackend {
    package func createDeclaredTables(_ schema: SchemaDeclaration) throws {
        for table in schema.tables {
            try connection.exec(SQLiteSchema.createTable(table))
            for trigger in SQLiteSchema.appendOnlyTriggers(table) {
                try connection.exec(trigger)
            }
        }
    }

    package func createDeclaredIndices(_ schema: SchemaDeclaration) throws {
        for index in schema.indices {
            try connection.exec(try SQLiteSchema.createIndex(index))
        }
    }
}
