import PersistenceKitSQLiteTestSupport
// SchemaLedgerVersionReadFixtures.swift
// SchemaLedgerVersionTests setup: both reads and the integer-ledger estate.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

/// The value `body` returns, or the `StorageError` it throws. Any other error is
/// recorded as an issue and returned as a backendError naming it, so a case can
/// read both members and assert on each without the first throw ending the test.
func schemaLedgerOutcome<T>(_ body: () async throws -> T) async -> Result<T, StorageError> {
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
func bothReads(
    _ storage: any Storage, _ kitID: String
) async -> (ledger: Result<SchemaLedgerVersion, StorageError>, current: Result<Int, StorageError>) {
    let ledger = await schemaLedgerOutcome { try await storage.schemaLedgerVersion(for: kitID) }
    let current = await schemaLedgerOutcome { try await storage.currentSchemaVersion(for: kitID) }
    return (ledger, current)
}

/// True when `result` is a thrown backendError, whatever its text.
func isBackendError<T>(_ result: Result<T, StorageError>) -> Bool {
    if case .failure(.backendError) = result { return true }
    return false
}

/// A SQLite estate at `url` whose ledger row for kit `k` holds the INTEGER
/// `stored`: kit `k` opens at version 1, then a raw UPDATE rewrites the row's
/// version. `stored` comes from the test's own argument list.
func ledgerWithIntegerVersionForK(_ stored: Int64, at url: URL) async throws {
    let setup = try makePlaintextSQLiteStorage(url)
    try await setup.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
    await setup.close()
    try executeRawFixtureSQL("UPDATE _storagekit_migrations SET version = \(stored) WHERE kit_id = 'k'", at: url)
}

/// The text rule 3 of the contract fixes for a TEXT ledger version of kit `k`.
let nonIntegerTextForK = "_storagekit_migrations.version for kit k is not an integer: stored as TEXT"
