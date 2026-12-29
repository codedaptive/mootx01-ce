import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

/// A schema for kit `tx` with no table and no migration.
private func emptySchema() -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: 1, tables: [], indices: [], migrations: [])
}

/// A PostgreSQL store on the database at `url`, with a two-connection pool.
private func makePostgreSQLStorage(_ url: String) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(connectionString: url, poolSize: 2)))
}

/// The StorageError that `body` throws. nil when `body` returns, or when it throws some
/// other error, which is recorded as an issue.
private func storageErrorOf(_ body: () async throws -> Void) async -> StorageError? {
    do {
        try await body()
        return nil
    } catch let error as StorageError {
        return error
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return nil
    }
}

/// The count of ordinary, partitioned and foreign tables outside the system and
/// temporary namespaces. A fixture check, not the code under test.
private let userTableCountSQL = """
    SELECT count(*)::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE c.relkind IN ('r', 'p', 'f') AND n.nspname NOT IN ('pg_catalog', 'information_schema')
      AND n.nspname !~ '^pg_(toast|temp)'
    """

/// The count of every relation outside the system and temporary namespaces, of any kind.
private let userRelationCountSQL = """
    SELECT count(*)::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_(toast|temp)'
    """

/// One relation the case creates in turn: the schema it lives in, the relkind the catalog
/// must report for it, and the statements that create and drop it. Its name is always
/// `pk_probe`.
private struct RelationShape {
    let label: String
    let schema: String
    let kind: String
    let create: String
    let drop: String
}

struct HasNoTablesPostgreSQLTests {

    /// A fresh database holds no user table. The call goes through the `Storage`
    /// existential, as a consumer's does.
    @Test(.freshPostgreSQLDatabase) func freshStorageHasNoTables() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage: any Storage = makePostgreSQLStorage(url)
        #expect(try await PostgreSQLTestDatabase.strings(userTableCountSQL, in: url) == ["0"],
                "the database must start with no user table")
        #expect(try await storage.hasNoTables())
        await storage.close()
    }

    /// An open whose schema declares no table still writes the ledger table in the estate
    /// schema, which is a table of the database, so the store has tables.
    @Test(.freshPostgreSQLDatabase) func ledgerOnlyStorageHasTables() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: emptySchema())
        #expect(try await storage.schemaLedgerVersion(for: "tx") != .absent,
                "the open must have written the ledger for the check to mean anything")
        #expect(try await storage.hasNoTables() == false)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func ordinaryTablePresenceIsIndependentOfRows() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA IF NOT EXISTS moot", in: url)
        _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE moot.pk_probe_empty (id integer)", in: url)
        let storage = makePostgreSQLStorage(url)
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent,
                "no ledger may be present for this to isolate the table")
        #expect(try await storage.hasNoTables() == false, "a table with no rows counts")
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func foreignTableWithoutLedgerHasTables() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA IF NOT EXISTS moot", in: url)
        _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE moot.pk_probe_legacy (id integer)", in: url)
        _ = try await PostgreSQLTestDatabase.strings("INSERT INTO moot.pk_probe_legacy VALUES (1)", in: url)
        let storage = makePostgreSQLStorage(url)
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent)
        #expect(try await storage.hasNoTables() == false)
        await storage.close()
    }

    /// A dataset table counts while it exists and stops counting when it is dropped. The
    /// store is never opened, so the dataset table is the only table there is.
    @Test(.freshPostgreSQLDatabase) func datasetPresenceTracksCreateAndDrop() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        let id = UUID()
        #expect(try await storage.hasNoTables())
        try await storage.datasetStore.createDataset(
            id: id, schema: DatasetSchema(columns: [.text("v")]), indexes: [])
        #expect(try await storage.hasNoTables() == false)
        try await storage.datasetStore.dropDataset(id: id)
        #expect(try await storage.hasNoTables())
        await storage.close()
    }

    /// A dataset whose column name is invalid is refused before the connection is touched,
    /// so the database holds no table afterwards.
    @Test(.freshPostgreSQLDatabase) func rejectedDatasetCreationDoesNotMaterialize() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        let error = await storageErrorOf {
            try await storage.datasetStore.createDataset(
                id: UUID(), schema: DatasetSchema(columns: [.text("bad name")]), indexes: [])
        }
        #expect(error == StorageError.invalidIdentifier(name: "bad name"))
        #expect(try await storage.hasNoTables())
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func postgresOnlyEstateTableKindsCount() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            for statement in [
                "CREATE SCHEMA IF NOT EXISTS moot_archive",
                "CREATE SCHEMA IF NOT EXISTS historical",
                "CREATE SCHEMA IF NOT EXISTS pk_legacy",
                "CREATE SCHEMA IF NOT EXISTS analytics",
                "CREATE SCHEMA IF NOT EXISTS moot",
                "CREATE FOREIGN DATA WRAPPER pk_probe_fdw",
                "CREATE SERVER pk_probe_server FOREIGN DATA WRAPPER pk_probe_fdw",
            ] {
                _ = try await read(statement)
            }
            let storage = makePostgreSQLStorage(url)
            let shapes = [
                RelationShape(label: "public ordinary table", schema: "public", kind: "r",
                              create: "CREATE TABLE public.pk_probe (id integer)",
                              drop: "DROP TABLE public.pk_probe"),
                RelationShape(label: "moot_archive ordinary table", schema: "moot_archive", kind: "r",
                              create: "CREATE TABLE moot_archive.pk_probe (id integer)",
                              drop: "DROP TABLE moot_archive.pk_probe"),
                RelationShape(label: "historical ordinary table", schema: "historical", kind: "r",
                              create: "CREATE TABLE historical.pk_probe (id integer)",
                              drop: "DROP TABLE historical.pk_probe"),
                RelationShape(label: "pk_* schema ordinary table", schema: "pk_legacy", kind: "r",
                              create: "CREATE TABLE pk_legacy.pk_probe (id integer)",
                              drop: "DROP TABLE pk_legacy.pk_probe"),
                RelationShape(label: "unrelated user schema ordinary table", schema: "analytics", kind: "r",
                              create: "CREATE TABLE analytics.pk_probe (id integer)",
                              drop: "DROP TABLE analytics.pk_probe"),
                RelationShape(label: "estate schema stray table", schema: "moot", kind: "r",
                              create: "CREATE TABLE moot.pk_probe (id integer)",
                              drop: "DROP TABLE moot.pk_probe"),
                RelationShape(label: "partitioned table", schema: "moot", kind: "p",
                              create: "CREATE TABLE moot.pk_probe (id integer) PARTITION BY RANGE (id)",
                              drop: "DROP TABLE moot.pk_probe"),
                RelationShape(label: "foreign table", schema: "moot", kind: "f",
                              create: "CREATE FOREIGN TABLE moot.pk_probe (id integer) SERVER pk_probe_server",
                              drop: "DROP FOREIGN TABLE moot.pk_probe"),
            ]
            for shape in shapes {
                _ = try await read(shape.create)
                let kinds = try await read(
                    "SELECT c.relkind::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace "
                        + "WHERE n.nspname = '\(shape.schema)' AND c.relname = 'pk_probe'")
                #expect(kinds == [shape.kind], "\(shape.label): the relation must exist for the check to mean anything")
                #expect(try await storage.hasNoTables() == (shape.schema != "moot"), "\(shape.label)")
                _ = try await read(shape.drop)
                #expect(try await storage.hasNoTables(), "\(shape.label) dropped: the database is empty again")
            }
            await storage.close()
        }
    }

    @Test(.freshPostgreSQLDatabase) func postgresExcludedRelationsDoNotCount() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            let storage = makePostgreSQLStorage(url)
            #expect(try await storage.hasNoTables())
            _ = try await read("CREATE VIEW moot.pk_probe_view AS SELECT 1 AS x")
            #expect(try await storage.hasNoTables(), "a view is not a table")
            _ = try await read("CREATE MATERIALIZED VIEW moot.pk_probe_matview AS SELECT 1 AS x")
            #expect(try await storage.hasNoTables(), "a materialized view is not a table")
            _ = try await read("CREATE INDEX pk_probe_matview_x ON moot.pk_probe_matview (x)")
            #expect(try await storage.hasNoTables(), "an index on a materialized view is not a table")
            _ = try await read("CREATE SEQUENCE moot.pk_probe_seq")
            #expect(try await storage.hasNoTables(), "a sequence is not a table")
            let excluded = try await read(
                "SELECT count(*)::text FROM pg_class WHERE relnamespace = 'moot'::regnamespace "
                    + "AND relname LIKE 'pk_probe%' AND relkind IN ('v', 'm', 'i', 'S')")
            #expect(excluded == ["4"],
                    "the view, materialized view, index and sequence must exist for the check to mean anything")

            _ = try await read("CREATE TEMP TABLE pk_probe_temp (id integer)")
            #expect(try await storage.hasNoTables(), "a temporary table of another session is not counted")
            await storage.close()
        }
    }

    /// A catalog read on a closed pool throws backendUnavailable. It is never reported as an
    /// empty database.
    @Test(.freshPostgreSQLDatabase) func catalogFailurePropagates() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: emptySchema())
        await storage.close()
        let error = await storageErrorOf { _ = try await storage.hasNoTables() }
        switch error {
        case .backendUnavailable?:
            break
        default:
            Issue.record("hasNoTables after close: expected backendUnavailable, got \(String(describing: error))")
        }
    }

    /// An open whose schema names an invalid table is refused before any SQL runs, so it
    /// writes no table and no ledger, and the fact stays true.
    @Test(.freshPostgreSQLDatabase) func rejectedOpenDoesNotMaterialize() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage: any Storage = makePostgreSQLStorage(url)
        let error = await storageErrorOf {
            try await storage.open(schema: SchemaDeclaration(kitID: "tx", version: 1, tables: [
                TableDeclaration(name: "a.b", columns: [.text("id")], primaryKey: ["id"]),
            ], indices: [], migrations: []))
        }
        #expect(error == StorageError.invalidIdentifier(name: "a.b"))
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent, "a refused open writes no ledger")
        #expect(try await storage.hasNoTables(), "a refused open writes no table")
        await storage.close()
    }

    /// The fact writes no relation. A second call gives the same answer, and the database
    /// keeps exactly the relations it had.
    @Test(.freshPostgreSQLDatabase) func factDoesNotWrite() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        let before = try await PostgreSQLTestDatabase.strings(userRelationCountSQL, in: url)
        #expect(try await storage.hasNoTables())
        #expect(try await storage.hasNoTables(), "a second call must give the same answer")
        #expect(try await PostgreSQLTestDatabase.strings(userRelationCountSQL, in: url) == before,
                "the fact creates no relation")
        await storage.close()
    }
}
