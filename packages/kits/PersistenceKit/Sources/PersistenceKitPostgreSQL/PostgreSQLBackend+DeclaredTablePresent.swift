import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    package func declaredTablePresent(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws -> Bool {
        for table in schema.tables where try await hasEstateTable(table.name, connection: conn) {
            return true
        }
        return false
    }
}
