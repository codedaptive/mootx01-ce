import PersistenceKitPostgreSQL
import PersistenceKit
@preconcurrency import PostgresNIO

private struct PlannedMove {
    let relation: SourceRelation
    let archivedName: String
}

private func alterKeyword(_ relkind: String) throws -> String {
    switch relkind {
    case "r", "p": return "ALTER TABLE"
    case "f": return "ALTER FOREIGN TABLE"
    case "v": return "ALTER VIEW"
    case "m": return "ALTER MATERIALIZED VIEW"
    case "S": return "ALTER SEQUENCE"
    case "i", "I": return "ALTER INDEX"
    default: throw StorageError.backendError(underlying: "unexpected relkind \(relkind)")
    }
}

private func movesOnItsOwn(_ relation: SourceRelation) -> Bool {
    switch relation.relkind {
    case "i", "I": return false
    case "S": return !relation.owned
    default: return true
    }
}

private func qualified(_ schema: String, _ name: String) -> String {
    "\(SQLQuoting.identifier(schema)).\(SQLQuoting.identifier(name))"
}

extension PostgreSQLLayoutHop {
    func archiveInTransaction(_ conn: PostgresConnection) async throws -> [ArchivedRelation] {
        let found = try await estateIDRelations(conn)
        guard !found.isEmpty else { return [] }

        let archiveSchema = PostgreSQLStorage.archiveSchemaName
        let manifest = qualified(archiveSchema, PostgreSQLStorage.archiveManifestTableName)
        try await conn.executeSimple("CREATE SCHEMA IF NOT EXISTS \(SQLQuoting.identifier(archiveSchema))", logger: logger)
        try await conn.executeSimple("""
            CREATE TABLE IF NOT EXISTS \(manifest) (
              "archived_name" TEXT PRIMARY KEY,
              "source_schema" TEXT NOT NULL,
              "source_name" TEXT NOT NULL,
              "relkind" TEXT NOT NULL
            )
            """, logger: logger)

        var planned: [PlannedMove] = []
        for relation in found {
            let base = try await archivedBaseName(relation, conn)
            let archivedName = try await firstFreeName(
                base: base, sourceSchema: relation.schema, conn)
            let keyword = try alterKeyword(relation.relkind)
            try await conn.executeSimple(
                "\(keyword) \(qualified(relation.schema, relation.name)) RENAME TO \(SQLQuoting.identifier(archivedName))",
                logger: logger)
            planned.append(PlannedMove(relation: relation, archivedName: archivedName))
        }

        for move in planned where movesOnItsOwn(move.relation) {
            let keyword = try alterKeyword(move.relation.relkind)
            try await conn.executeSimple(
                "\(keyword) \(qualified(move.relation.schema, move.archivedName)) SET SCHEMA \(SQLQuoting.identifier(archiveSchema))",
                logger: logger)
        }

        for move in planned {
            try await conn.executeDrained(
                "INSERT INTO \(manifest) (\"archived_name\", \"source_schema\", \"source_name\", \"relkind\") VALUES ($1, $2, $3, $4)",
                bindings: [
                    .text(move.archivedName),
                    .text(move.relation.schema),
                    .text(move.relation.name),
                    .text(move.relation.relkind),
                ],
                logger: logger)
        }

        return planned.map {
            ArchivedRelation(
                sourceSchema: $0.relation.schema,
                sourceName: $0.relation.name,
                archivedName: $0.archivedName)
        }
    }
}
