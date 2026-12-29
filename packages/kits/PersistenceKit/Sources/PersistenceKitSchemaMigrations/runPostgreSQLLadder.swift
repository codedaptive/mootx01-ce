import PersistenceKit
import PersistenceKitPostgreSQL

func runPostgreSQLLadder(on storage: PostgreSQLStorage, to schema: SchemaDeclaration) async throws {
    try await storage.ladderWrite { conn in
        try schema.validateTableNames()
        try await storage.backend.runLadder(schema, connection: conn)
    }
}
