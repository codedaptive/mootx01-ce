import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL

package protocol StorageLayoutLedgerFixtures {}

package extension StorageLayoutLedgerFixtures {
    static var kitK: SchemaDeclaration { SchemaDeclaration(kitID: "k", version: 1, tables: []) }

    func makeLayoutStorage(_ url: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: url, poolSize: 2)))
    }

    func buildOldLayout(_ url: String) async throws {
        let setup = makeLayoutStorage(url)
        try await setup.open(schema: Self.kitK)
        await setup.close()
        _ = try await PostgreSQLTestDatabase.strings(
            #"DELETE FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout'"#, in: url)
        _ = try await PostgreSQLTestDatabase.strings(
            #"ALTER TABLE "moot"."_storagekit_audit" DROP COLUMN "reason""#, in: url)
    }

    func layoutRow(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings(
            #"SELECT "value" FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout'"#,
            in: url)
    }

    func metaRows(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings(
            #"SELECT "key" || '=' || "value" FROM "moot"."_storagekit_meta" ORDER BY 1"#, in: url)
    }

    func tableList(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings("""
            SELECT n.nspname || '.' || c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1
            """, in: url)
    }

    func layoutSnapshot(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            var snapshot = try await read("""
                WITH relations AS (SELECT oid, xmin FROM pg_class WHERE relnamespace = 'moot'::regnamespace)
                SELECT concat('class:', oid, ':', xmin) FROM relations
                UNION ALL SELECT concat('attribute:', attrelid, ':', attnum, ':', xmin) FROM pg_attribute
                    WHERE attrelid IN (SELECT oid FROM relations)
                UNION ALL SELECT concat('index:', indexrelid, ':', xmin) FROM pg_index
                    WHERE indexrelid IN (SELECT oid FROM relations)
                UNION ALL SELECT concat('proc:', oid, ':', xmin) FROM pg_proc WHERE pronamespace = 'moot'::regnamespace
                UNION ALL SELECT concat('trigger:', oid, ':', xmin) FROM pg_trigger
                    WHERE tgrelid IN (SELECT oid FROM relations) ORDER BY 1
                """)
            for table in try await read("""
                SELECT quote_ident(relname) FROM pg_class WHERE relnamespace = 'moot'::regnamespace
                AND relkind IN ('r','p','f') ORDER BY 1
                """) {
                snapshot += try await read("SELECT concat(t.tableoid, ':', t.xmin, ':', to_jsonb(t)) FROM moot.\(table) t ORDER BY 1")
            }
            return snapshot
        }
    }
}
