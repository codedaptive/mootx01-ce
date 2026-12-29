// PostgreSQLTransactionEndedTests.swift
//
// PERSISTENCEKIT_SPEC B-2c on PostgreSQL: after a statement of a block fails,
// the server has aborted the transaction, so every later operation on the
// transaction's stores and the COMMIT fail with `transactionEnded`, even when
// the block caught the first error.
//
// The unit cases drive the transaction state and the COMMIT gate
// (`PostgreSQLBackend.runBlockThenGate`) without a server, through the DEBUG
// seam `injectStatementFailure()`. The live case runs on POSTGRES_TEST_URL;
// when it is absent the case is a recorded skip, or a failure when
// POSTGRES_TEST_REQUIRED is exactly 1.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

private struct NotAStatementError: Error {}
private struct BlockError: Error {}

private func isTransactionEnded(_ error: any Error) -> Bool {
    if case StorageError.transactionEnded = error { return true }
    return false
}

@Suite("PostgreSQL B-2c: a failed statement ends the block's transaction")
struct PostgreSQLTransactionEndedTests {

    @Test func caughtStatementFailureRefusesLaterOperationsAndTheCommit() async throws {
        let state = PostgreSQLTransactionState()
        state.injectStatementFailure()
        await #expect {
            try await PostgreSQLBackend.runBlockThenGate(state: state) {
                // The block catches the statement's error and carries on.
                do {
                    try await state.run { _ = Issue.record("the injected operation must not run its body") }
                } catch StorageError.backendError {
                    #expect(state.isEnded)
                }
                // A later operation is refused before its body runs.
                do {
                    try await state.run { _ = Issue.record("a refused operation must not run its body") }
                    Issue.record("an operation after a failed statement must be refused")
                } catch {
                    #expect(isTransactionEnded(error))
                }
            }
        } throws: { isTransactionEnded($0) }
    }

    @Test func statementFailureInsideAnOperationMarksThroughTheTaskLocal() async throws {
        let state = PostgreSQLTransactionState()
        #expect(PostgreSQLTransactionState.current == nil)
        let failure = StorageError.backendError(underlying: "PG query failed: duplicate key")
        await #expect(throws: StorageError.self) {
            try await state.run {
                // What executeParameterized does when its statement fails.
                #expect(PostgreSQLTransactionState.current === state)
                PostgreSQLTransactionState.current?.markStatementFailed(failure)
                throw failure
            }
        }
        #expect(PostgreSQLTransactionState.current == nil)
        #expect(state.isEnded)
        #expect(throws: StorageError.self) { try state.ensureOpen(before: "COMMIT") }
    }

    @Test func errorThatIsNotAStatementFailureDoesNotMark() async throws {
        // A decrypt or decode error inside an operation leaves the server
        // transaction intact: the block may catch it, carry on, and commit.
        let state = PostgreSQLTransactionState()
        let result = try await PostgreSQLBackend.runBlockThenGate(state: state) {
            do {
                try await state.run { throw NotAStatementError() }
            } catch is NotAStatementError {}
            return try await state.run { 42 }
        }
        #expect(result == 42)
        #expect(!state.isEnded)
    }

    @Test func blockErrorPropagatesUnchanged() async throws {
        let state = PostgreSQLTransactionState()
        await #expect(throws: BlockError.self) {
            try await PostgreSQLBackend.runBlockThenGate(state: state) { throw BlockError() }
        }
        #expect(!state.isEnded)
    }

    // MARK: Live (POSTGRES_TEST_URL)

    private static let schema = SchemaDeclaration(
        kitID: "TxEnded",
        version: 1,
        tables: [TableDeclaration(name: "tx_ended_items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    @Test(.freshPostgreSQLDatabase) func liveCaughtDuplicateKeyRollsTheBlockBack() async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1)))
        try await storage.open(schema: Self.schema)
        let existing = UUID()
        let later = UUID()
        _ = try await storage.rowStore.insert(table: "tx_ended_items",
                                              values: ["id": .uuid(existing), "val": .text("a")])
        await #expect {
            try await storage.transaction { txn in
                do {
                    _ = try await txn.rowStore.insert(table: "tx_ended_items",
                                                      values: ["id": .uuid(existing), "val": .text("dup")])
                } catch {
                    #expect(!isTransactionEnded(error))
                }
                do {
                    _ = try await txn.rowStore.insert(table: "tx_ended_items",
                                                      values: ["id": .uuid(later), "val": .text("b")])
                    Issue.record("a write after a failed statement must be refused")
                } catch {
                    #expect(isTransactionEnded(error))
                }
            }
        } throws: { isTransactionEnded($0) }
        let rows = try await storage.rowStore.query(
            table: "tx_ended_items", where: .eq(Column(table: "tx_ended_items", name: "id"), .uuid(later)),
            orderBy: [], limit: 1, offset: nil)
        #expect(rows.isEmpty)
        // The storage is usable afterwards.
        _ = try await storage.rowStore.insert(table: "tx_ended_items",
                                              values: ["id": .uuid(later), "val": .text("c")])
        await storage.close()
    }
}
