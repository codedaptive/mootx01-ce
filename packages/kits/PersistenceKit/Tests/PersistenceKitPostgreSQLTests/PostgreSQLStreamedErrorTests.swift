// PostgreSQLStreamedErrorTests.swift
//
// PERSISTENCEKIT_SPEC B-2c: a statement the server fails while its rows
// stream raises the same typed `StorageError` as one failing at the start,
// pooled and inside a transaction block, and in a block it marks the
// transaction.
//
// The failure is forced with a view whose WHERE clause calls a function that
// raises on the third row, after the statement has started. The message is
// the append-only trigger's own text ("table <name> is append-only", P0001),
// so the mapped error is the typed `appendOnlyViolation`, not a
// `backendError` that any failure would give.
//
// Which case is the gate: the pooled case. A pooled read loop iterated the
// driver's rows directly and let the raw `PSQLError` through, which the
// pooled case's raw-driver check shows. The block case guards the block
// path, which `PostgreSQLTransactionState.run` mapped by catching the
// `PSQLError` and now maps in `PostgreSQLRows`. The simple-statement case is
// a gate too: `executeSimple` discarded its rows unread, so the failure was
// never raised (the raw-driver check shows `query` returns before it
// arrives). The loop-body case shows an
// error raised while decoding a row is not a failed statement: the block
// goes on and commits.
// Live only, on POSTGRES_TEST_URL; when it is absent each case is a recorded
// skip, or a failure when POSTGRES_TEST_REQUIRED is exactly 1.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Testing

@Suite("PostgreSQL errors raised while rows stream", .serialized)
struct PostgreSQLStreamedErrorTests {

    private static let schema = SchemaDeclaration(
        kitID: "PostgreSQLStreamedErrorTests",
        version: 1,
        tables: [
            TableDeclaration(name: "midstream_items", columns: [.text("label")], primaryKey: ["label"]),
            TableDeclaration(name: "midstream_typed", columns: [.text("label"), .int("n")], primaryKey: ["label"]),
        ])

    /// The test's own database as the estate, with rows a, b, c and the view
    /// `midstream_scan`, whose scan raises on row c after a and b are sent.
    private func openStorage() async throws -> PostgreSQLStorage? {
        guard let cs = PostgreSQLTestDatabase.url else { return nil }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1)))
        try await storage.open(schema: Self.schema)
        for label in ["a", "b", "c"] {
            _ = try await storage.rowStore.insert(table: "midstream_items", values: ["label": .text(label)])
        }
        let connection = try await storage.pool.acquire()
        let logger = await storage.backend.logger
        try await connection.executeSimple("""
            CREATE FUNCTION midstream_check(label text) RETURNS boolean LANGUAGE plpgsql AS $$
            BEGIN
                IF label = 'c' THEN RAISE EXCEPTION 'table midstream_items is append-only'; END IF;
                RETURN true;
            END $$
            """, logger: logger)
        try await connection.executeSimple(
            "CREATE VIEW midstream_scan AS SELECT label FROM midstream_items WHERE midstream_check(label)",
            logger: logger)
        await storage.pool.release(connection)
        return storage
    }

    private func isAppendOnly(_ error: any Error) -> Bool {
        if case StorageError.appendOnlyViolation(let table) = error { return table == "midstream_items" }
        return false
    }

    private func isTransactionEnded(_ error: any Error) -> Bool {
        if case StorageError.transactionEnded = error { return true }
        return false
    }

    /// Pooled: `query` and `count` raise the typed error, never a raw
    /// driver error, and the storage is usable afterwards.
    @Test(.freshPostgreSQLDatabase) func livePooledScanFailingMidStreamRaisesTheTypedError() async throws {
        guard let storage = try await openStorage() else { return }
        // The premise, read through the driver alone: `query` returns (the
        // statement started and described its rows), and the failure comes
        // from the row iterator as a raw `PSQLError`. That is what a read
        // loop saw before `PostgreSQLRows` mapped it. The server sends rows a
        // and b in the same buffer as the error, so the driver may hand out
        // none of them first; the count is printed, not asserted.
        let connection = try await storage.pool.acquire()
        let raw = try await connection.query(
            PostgresQuery(unsafeSQL: "SELECT label FROM midstream_scan"), logger: await storage.backend.logger)
        var before = 0
        do {
            for try await _ in raw { before += 1 }
            Issue.record("the raw scan must fail")
        } catch {
            print("raw driver: \(before) rows, then \(type(of: error))")
            #expect(error is PSQLError)
        }
        await storage.pool.release(connection)
        do {
            _ = try await storage.rowStore.query(
                table: "midstream_scan", where: nil, orderBy: [], limit: nil, offset: nil)
            Issue.record("a scan the server fails must throw")
        } catch {
            print("pooled query: \(error)")
            #expect(isAppendOnly(error), "got \(error)")
        }
        do {
            _ = try await storage.rowStore.count(table: "midstream_scan", where: nil)
            Issue.record("a count the server fails must throw")
        } catch {
            print("pooled count: \(error)")
            #expect(isAppendOnly(error), "got \(error)")
        }
        #expect(try await storage.rowStore.count(table: "midstream_items", where: nil) == 3)
        await storage.close()
    }

    /// In a block: the scan raises the typed error and marks the transaction,
    /// so the next operation and the COMMIT are refused with
    /// `transactionEnded`.
    @Test(.freshPostgreSQLDatabase) func liveBlockScanFailingMidStreamRaisesTheTypedErrorAndEndsTheBlock() async throws {
        guard let storage = try await openStorage() else { return }
        await #expect {
            try await storage.transaction { txn in
                do {
                    _ = try await txn.rowStore.query(
                        table: "midstream_scan", where: nil, orderBy: [], limit: nil, offset: nil)
                    Issue.record("a scan the server fails must throw")
                } catch {
                    print("block query: \(error)")
                    #expect(self.isAppendOnly(error), "got \(error)")
                }
                do {
                    _ = try await txn.rowStore.count(table: "midstream_items", where: nil)
                    Issue.record("an operation after a failed statement must be refused")
                } catch {
                    print("block next operation: \(error)")
                    #expect(self.isTransactionEnded(error), "got \(error)")
                }
            }
        } throws: { isTransactionEnded($0) }
        #expect(try await storage.rowStore.count(table: "midstream_items", where: nil) == 3)
        await storage.close()
    }

    /// `executeSimple` (transaction control, DDL, a kit's custom migration
    /// SQL) reads its result to the end, so a statement that returns rows and
    /// fails while they stream raises its typed error instead of leaving it
    /// unread on the connection. The connection is usable afterwards.
    @Test(.freshPostgreSQLDatabase) func liveSimpleStatementFailingMidStreamRaisesTheTypedError() async throws {
        guard let storage = try await openStorage() else { return }
        let connection = try await storage.pool.acquire()
        let logger = await storage.backend.logger
        do {
            try await connection.executeSimple("SELECT label FROM midstream_scan", logger: logger)
            Issue.record("a simple statement the server fails while rows stream must throw")
        } catch {
            print("simple statement: \(error)")
            #expect(isAppendOnly(error), "got \(error)")
        }
        // The connection goes back to the pool even when the check fails.
        do {
            try await connection.executeSimple("SELECT 1", logger: logger)
        } catch {
            Issue.record("the connection must be usable afterwards: \(error)")
        }
        await storage.pool.release(connection)
        await storage.close()
    }

    /// In a block, an error raised while decoding a row (here a column whose
    /// server type was changed to TEXT under its declared INT) is
    /// `corruptStoredValue` and does not mark the transaction: the next
    /// operation runs and the block commits.
    @Test(.freshPostgreSQLDatabase) func liveBlockRowDecodeErrorDoesNotEndTheBlock() async throws {
        guard let storage = try await openStorage() else { return }
        _ = try await storage.rowStore.insert(table: "midstream_typed", values: ["label": .text("x"), "n": .int(1)])
        let connection = try await storage.pool.acquire()
        try await connection.executeSimple(
            #"ALTER TABLE "midstream_typed" ALTER COLUMN "n" TYPE TEXT USING "n"::text"#,
            logger: await storage.backend.logger)
        await storage.pool.release(connection)
        try await storage.transaction { txn in
            do {
                _ = try await txn.rowStore.query(
                    table: "midstream_typed", where: nil, orderBy: [], limit: nil, offset: nil)
                Issue.record("a row that does not decode must throw")
            } catch StorageError.corruptStoredValue(let table, let column, _) {
                print("block row decode: corruptStoredValue(\(table), \(column))")
                #expect(table == "midstream_typed" && column == "n")
            }
            let after = try await txn.rowStore.count(table: "midstream_items", where: nil)
            print("block next operation after a decode error: count \(after)")
            #expect(after == 3)
            _ = try await txn.rowStore.insert(table: "midstream_items", values: ["label": .text("d")])
        }
        #expect(try await storage.rowStore.count(table: "midstream_items", where: nil) == 4)
        await storage.close()
    }
}
