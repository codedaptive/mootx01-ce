extension SQLiteBackend {
    func createCurrentStorageLayout() throws {
        try connection.exec(SQLiteSchema.migrationsTableSQL)
        try connection.exec(SQLiteSchema.blobTableSQL)
        try connection.exec(SQLiteSchema.auditTableSQL)
        try createAuditChronoIndexes()
        try stampStorageLayout()
    }
}
