// SchemaLedgerVersionPostgreSQLTests.swift
//
// `Storage.schemaLedgerVersion(for:)` on PostgreSQL, and `currentSchemaVersion(for:)`
// read through the same path (S-195 / S-213). The ledger is `_storagekit_meta`.
//
// Live: each case runs on a database of its own (`.freshPostgreSQLDatabase`).
// Without POSTGRES_TEST_URL each is a recorded skip, or a failure when
// POSTGRES_TEST_REQUIRED is exactly 1, as the other PostgreSQL cases are.
//
// Timing: each case takes 2.5-5.6 s, and all of it is the `.freshPostgreSQLDatabase`
// setup every PostgreSQL suite pays (create and seed a database of its own); the
// reads themselves are milliseconds. TableExistsPostgreSQLTests cases took the same
// 2.45-2.60 s in the same run as these 2.42-2.57 s.
//
// The rules each case pins:
//   - `.absent` exactly when no pg_class row of relkind 'r' or 'p' resolves at
//     `_storagekit_meta`; `currentSchemaVersion(for:)` then reads 0, not a throw;
//   - a ledger with no row for the kit is `.version(0)`, never `.absent`;
//   - the read creates no `_storagekit_meta` (the pool still creates schema `moot`
//     on first connection, SPEC I-9a);
//   - a closed pool throws backendUnavailable, never absent or 0.
// The damaged-ledger and non-integer-row gates (G8, G9, G11) are SQLite's and
// live in the SQLite suite only.

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

/// `t(id text pk, n integer)`: the one table the schemas declare.
private let tableT = TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])

/// A PostgreSQL store on the database at `url`, with a two-connection pool.
private func makePostgreSQLStorage(_ url: String) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(connectionString: url, poolSize: 2)))
}

/// The value `body` returns, or the `StorageError` it throws. Any other error is
/// recorded as an issue and returned as a backendError naming it, so a case can
/// read both members and assert on each without the first throw ending the test.
private func outcome<T>(_ body: () async throws -> T) async -> Result<T, StorageError> {
    do {
        return .success(try await body())
    } catch let error as StorageError {
        return .failure(error)
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return .failure(.backendError(underlying: "non-StorageError: \(error)"))
    }
}

/// Both reads for `kitID`: the new member and `currentSchemaVersion(for:)`.
private func bothReads(
    _ storage: any Storage, _ kitID: String
) async -> (ledger: Result<SchemaLedgerVersion, StorageError>, current: Result<Int, StorageError>) {
    let ledger = await outcome { try await storage.schemaLedgerVersion(for: kitID) }
    let current = await outcome { try await storage.currentSchemaVersion(for: kitID) }
    return (ledger, current)
}

/// True when `result` is a thrown backendUnavailable, whatever its reason.
private func isBackendUnavailable<T>(_ result: Result<T, StorageError>) -> Bool {
    if case .failure(.backendUnavailable) = result { return true }
    return false
}

struct SchemaLedgerVersionPostgreSQLTests {

    /// G2. A new database with no open has no ledger: absent, and 0. The reads
    /// create no `_storagekit_meta`, checked on the catalog and by a second read.
    @Test(.freshPostgreSQLDatabase) func newDatabaseWithoutOpenIsAbsent() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        let first = await bothReads(storage, "k")
        #expect(first.ledger == .success(.absent))
        #expect(first.current == .success(0))
        let second = await outcome { try await storage.schemaLedgerVersion(for: "k") }
        #expect(second == .success(.absent))
        let ledgers = try await PostgreSQLTestDatabase.strings(
            "SELECT relname::text FROM pg_class WHERE relname = '_storagekit_meta'", in: url)
        #expect(ledgers.isEmpty, "the reads must not create the ledger; found \(ledgers)")
        await storage.close()
    }

    /// G4. After kit `a` opens at version 1, `a` reads version 1 and `b`, which has
    /// no row, reads version 0, not absent.
    @Test(.freshPostgreSQLDatabase) func openedKitReadsItsVersionAndOtherKitReadsZero() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "a", version: 1, tables: [tableT]))
        let a = await bothReads(storage, "a")
        #expect(a.ledger == .success(.version(1)))
        #expect(a.current == .success(1))
        let b = await bothReads(storage, "b")
        #expect(b.ledger == .success(.version(0)))
        #expect(b.current == .success(0))
        await storage.close()
    }

    /// G5. A version-0 schema writes no ledger row, but open created the ledger, so
    /// the answer is version 0, not absent.
    @Test(.freshPostgreSQLDatabase) func openAtVersionZeroIsVersionZeroNotAbsent() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 0, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(0)))
        #expect(reads.current == .success(0))
        await storage.close()
    }

    /// G6. migrate on a fresh store that was never opened creates the ledger and
    /// stamps the kit.
    @Test(.freshPostgreSQLDatabase) func migrateWithoutOpenReadsVersionOne() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.migrate(to: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(1)))
        #expect(reads.current == .success(1))
        await storage.close()
    }

    /// G7. An open refused for an invalid table name runs before any ledger DDL, so
    /// the ledger stays absent.
    @Test(.freshPostgreSQLDatabase) func refusedOpenLeavesLedgerAbsent() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        let bad = TableDeclaration(name: "a.b", columns: [.text("id")], primaryKey: ["id"])
        let refusal = await outcome { try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [bad])) }
        if case .failure(let error) = refusal {
            #expect(error == .invalidIdentifier(name: "a.b"))
        } else {
            Issue.record("open with table a.b must be refused")
        }
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.absent))
        #expect(reads.current == .success(0))
        await storage.close()
    }

    /// G10. After `close()` the pool refuses checkouts. Both reads fail with
    /// backendUnavailable, never absent or 0.
    @Test(.freshPostgreSQLDatabase) func closedPoolThrowsBackendUnavailable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        await storage.close()
        let reads = await bothReads(storage, "k")
        #expect(isBackendUnavailable(reads.ledger), "schemaLedgerVersion: got \(reads.ledger)")
        #expect(isBackendUnavailable(reads.current), "currentSchemaVersion(for:): got \(reads.current)")
    }
}
