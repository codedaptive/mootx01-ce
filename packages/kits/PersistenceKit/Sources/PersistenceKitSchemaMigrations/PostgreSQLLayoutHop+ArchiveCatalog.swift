import PersistenceKitPostgreSQL
import PersistenceKit
@preconcurrency import PostgresNIO

private func sourceOrder(_ x: SourceRelation, _ y: SourceRelation) -> Bool {
    let xs = Array(x.schema.utf8)
    let ys = Array(y.schema.utf8)
    if xs != ys { return xs.lexicographicallyPrecedes(ys) }
    return Array(x.name.utf8).lexicographicallyPrecedes(Array(y.name.utf8))
}

extension PostgreSQLLayoutHop {
    func estateIDRelations(_ conn: PostgresConnection) async throws -> [SourceRelation] {
        let rows = try await conn.executeParameterized("""
            SELECT n.nspname::text AS schema_name, c.relname::text AS relation_name,
                   c.relkind::text AS relkind,
                   EXISTS (SELECT 1 FROM pg_depend d
                            WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid
                              AND d.deptype IN ('a', 'i')) AS owned
              FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE c.relkind IN ('r', 'p', 'v', 'm', 'S', 'f', 'i', 'I')
            """, bindings: [], logger: logger)
        var all: [SourceRelation] = []
        for try await row in rows {
            let access = row.makeRandomAccess()
            all.append(SourceRelation(
                schema: try access["schema_name"].decode(String.self, context: .default),
                name: try access["relation_name"].decode(String.self, context: .default),
                relkind: try access["relkind"].decode(String.self, context: .default),
                owned: try access["owned"].decode(Bool.self, context: .default)))
        }
        return all
            .filter { isEstateIDSchemaName($0.schema) }
            .sorted(by: sourceOrder)
    }

    func archivedBaseName(_ relation: SourceRelation, _ conn: PostgresConnection) async throws -> String {
        let rows = try await conn.executeParameterized(
            "SELECT 'a_' || md5($1) AS archived_name",
            bindings: [.text("\(relation.schema).\(relation.name)")],
            logger: logger)
        var names: [String] = []
        for try await row in rows {
            names.append(try row.makeRandomAccess()["archived_name"].decode(String.self, context: .default))
        }
        guard let name = names.first else {
            throw StorageError.backendError(underlying: "md5 returned no row")
        }
        return name
    }

    func firstFreeName(base: String, sourceSchema: String, _ conn: PostgresConnection) async throws -> String {
        var candidate = base
        var suffix = 1
        while try await isNameTaken(candidate, sourceSchema: sourceSchema, conn) {
            suffix += 1
            candidate = "\(base)_\(suffix)"
        }
        return candidate
    }

    private func isNameTaken(_ name: String, sourceSchema: String, _ conn: PostgresConnection) async throws -> Bool {
        let count = try await conn.executeCountingReturnedRows("""
            SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname::text IN ($1, $2) AND c.relname::text = $3
            UNION ALL
            SELECT 1 FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace
             WHERE n.nspname::text IN ($1, $2) AND t.typname::text IN ($3, '_' || $3)
            """, bindings: [
                .text(PostgreSQLStorage.archiveSchemaName),
                .text(sourceSchema),
                .text(name),
            ], logger: logger)
        return count > 0
    }
}
