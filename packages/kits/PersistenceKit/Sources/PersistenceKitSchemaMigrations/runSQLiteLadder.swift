import PersistenceKit
import PersistenceKitSQLite

func runSQLiteLadder(on storage: SQLiteStorage, to schema: SchemaDeclaration) async throws {
    try await storage.ladderWrite { backend in
        try schema.validateTableNames()
        try backend.runLadder(schema)
    }
}
