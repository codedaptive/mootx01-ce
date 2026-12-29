import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct DatabaseHasUserTablesPostgreSQLIntegrationTests {
    let url: String
    let storage: any Storage

    init() throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        self.url = url
        storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
    }

    @Test(.freshPostgreSQLDatabase, arguments: [
        ([String](), false, true),
        (["CREATE TABLE public.pk_probe (id integer)"], true, true),
        (["CREATE TABLE public.pk_probe (id integer) PARTITION BY RANGE (id)"], true, true),
        (["CREATE FOREIGN DATA WRAPPER pk_probe_fdw",
          "CREATE SERVER pk_probe_server FOREIGN DATA WRAPPER pk_probe_fdw",
          "CREATE FOREIGN TABLE public.pk_probe (id integer) SERVER pk_probe_server"], true, true),
        (["CREATE SCHEMA analytics", "CREATE TABLE analytics.pk_probe (id integer)"], true, true),
        (["CREATE SCHEMA IF NOT EXISTS moot", "CREATE TABLE moot.pk_probe (id integer)"], true, false)
    ])
    func distinguishesDatabaseFromEstate(statements: [String], databaseHasTables: Bool, estateEmpty: Bool) async throws {
        for sql in statements {
            _ = try await PostgreSQLTestDatabase.strings(sql, in: url)
        }
        #expect(try await storage.databaseHasUserTables() == databaseHasTables)
        #expect(try await storage.hasNoTables() == estateEmpty)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase)
    func ignoresViewsSequencesAndOtherSessionTempTables() async throws {
        try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
            _ = try await execute("CREATE VIEW public.pk_view AS SELECT 1 AS id")
            _ = try await execute("CREATE SEQUENCE public.pk_sequence")
            _ = try await execute("CREATE TEMP TABLE pk_temp (id integer)")
            #expect(try await storage.databaseHasUserTables() == false)
        }
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase)
    func repeatedProbesLeaveRelationCountUnchanged() async throws {
        let countSQL = """
            SELECT count(*)::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_(toast|temp)'
            """
        let before = try await PostgreSQLTestDatabase.strings(countSQL, in: url)
        #expect(try await storage.databaseHasUserTables() == false)
        #expect(try await storage.databaseHasUserTables() == false)
        #expect(try await PostgreSQLTestDatabase.strings(countSQL, in: url) == before)
        await storage.close()
    }
}
