// PostgreSQLTransactionState.swift
//
// The B-2c failed-statement state of one PostgreSQL transaction.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging
import Synchronization

/// PERSISTENCEKIT_SPEC B-2c on PostgreSQL: whether a statement of this
/// transaction has failed.
///
/// A statement error makes the server abort the transaction: every later
/// statement in it fails, and a COMMIT rolls it back while the client sees
/// success. So the first failed statement marks the transaction. That
/// statement fails with its own error; every later operation on the
/// transaction's stores, reads included, and the COMMIT fail with
/// `StorageError.transactionEnded`, even when the block caught the first
/// error. The marking is per statement, not per operation: an operation also
/// decrypts and decodes rows, and an error there (no statement failed, the
/// server transaction is intact) does not mark.
///
/// Marked by `executeSimple`, `executeParameterized` and the row sequence it
/// returns (`PostgreSQLRows`, for an error raised while rows stream in),
/// which see `current` while an operation of
/// this transaction runs. Each raises the mapped `StorageError`
/// (`postgresStorageError`), never a raw driver error, except that a
/// cancellation while rows stream marks the transaction and is rethrown as
/// the `CancellationError` it is. The kits issue
/// no SAVEPOINT on PostgreSQL, so no statement error is scoped below the
/// transaction.
final class PostgreSQLTransactionState: Sendable {
    /// The transaction whose operation is running in this task, if any.
    @TaskLocal static var current: PostgreSQLTransactionState?

    private struct Flags {
        var ended = false
        var detail = ""
        /// DEBUG seam: the next operation fails as if its statement failed.
        var injectStatementFailure = false
    }

    private let flags = Mutex(Flags())

    init() {}

    /// Whether a statement of this transaction has failed.
    var isEnded: Bool { flags.withLock { $0.ended } }

    /// Mark the transaction ended after its statement failed with `error`.
    /// The first failure's text is kept for the refusals that follow.
    func markStatementFailed(_ error: any Error) {
        flags.withLock { f in
            guard !f.ended else { return }
            f.ended = true
            f.detail = "\(error)"
        }
    }

    /// Fail with `transactionEnded` when a statement of this transaction has
    /// failed. `step` names what is refused: an operation, or the COMMIT.
    func ensureOpen(before step: String) throws {
        let refusal: String? = flags.withLock { f in
            f.ended ? f.detail : nil
        }
        if let refusal {
            throw StorageError.transactionEnded(
                detail: "\(step) refused: an earlier statement in the block failed and PostgreSQL aborted the transaction: \(refusal)")
        }
    }

    /// Run one operation of this transaction: refused once it is marked, and
    /// with `current` set so its statements mark it when they fail.
    func run<T>(_ body: () async throws -> T) async throws -> T {
        try ensureOpen(before: "operation")
        #if DEBUG
        if flags.withLock({ f in defer { f.injectStatementFailure = false }; return f.injectStatementFailure }) {
            let injected = StorageError.backendError(underlying: "PG query failed: injected statement failure")
            markStatementFailed(injected)
            throw injected
        }
        #endif
        return try await Self.$current.withValue(self) { try await body() }
    }

    #if DEBUG
    /// Test seam (DEBUG builds, `@testable import`): the next operation fails
    /// as a failed statement does, marking the transaction, without a server.
    func injectStatementFailure() {
        flags.withLock { $0.injectStatementFailure = true }
    }
    #endif
}
