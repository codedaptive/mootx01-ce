// SQLiteBackend+IndicesDropped.swift
//
// The backend half of `SQLiteStorage.withIndicesDropped`: the refusals checked
// before any DDL, and the per-name window that drops an index on its first
// open and recreates it from its declaration on its last close. Each name's
// count and its DDL run inside one gated write, so no other write, and no other
// window on the same name, runs between them.

import Foundation
import PersistenceKit

extension SQLiteBackend {

    /// The declarations of `names`, duplicates once, in the order given, after
    /// the admission refusal and every name's check; nothing is touched. The
    /// names are checked behind another task's open transaction, against the
    /// registry its COMMIT or ROLLBACK left. Refuses the first undeclared or
    /// UNIQUE name with `invalidQuery`.
    func droppableIndices(_ names: [String]) async throws -> [IndexDeclaration] {
        try refuseWriteBeforeActivation(operation: "withIndicesDropped")
        return try await afterForeignTransaction { backend in
            var seen: Set<String> = []
            var declarations: [IndexDeclaration] = []
            for name in names where seen.insert(name).inserted {
                guard let declaration = backend.declaredIndices[name] else {
                    throw StorageError.invalidQuery(
                        detail: "withIndicesDropped: index \"\(name)\" is not declared on this storage")
                }
                guard !declaration.unique else {
                    throw StorageError.invalidQuery(
                        detail: "withIndicesDropped: index \"\(name)\" is UNIQUE; dropping it would let duplicates in")
                }
                declarations.append(declaration)
            }
            return declarations
        }
    }

    /// Open one window on `name`: the first open window drops the index. The
    /// count goes up only after the DROP succeeded. Returns the failure's
    /// detail, `drop index "<name>" failed: <text>`, or nil when it opened.
    /// A failed DROP reports SQLite's own message, even when it ended the
    /// transaction and the gated write threw.
    func openIndexWindow(_ name: String) async -> String? {
        let token = UUID()
        var failure: String?
        do {
            try await gatedWrite { backend in
                let count = backend.indexWindowCounts[name, default: 0]
                if count == 0 {
                    guard backend.runIndexWindowStatement(
                        "DROP INDEX IF EXISTS \(SQLQuoting.identifier(name))", token: token) else { return }
                }
                backend.indexWindowCounts[name] = count + 1
            }
        } catch {
            failure = Self.indexWindowErrorText(error)
        }
        return (indexWindowStatementFailures.removeValue(forKey: token) ?? failure)
            .map { "drop index \"\(name)\" failed: " + $0 }
    }

    /// Close one window on each of `declarations`, every one attempted, and
    /// return the first failure's detail, `recreate index "<name>" failed:
    /// <text>`, or nil when all closed cleanly.
    func closeIndexWindows(_ declarations: [IndexDeclaration]) async -> String? {
        var firstFailure: String?
        for declaration in declarations {
            let failure = await closeIndexWindow(declaration)
            if firstFailure == nil { firstFailure = failure }
        }
        return firstFailure
    }

    /// Close one window on `declaration`: the last open window recreates the
    /// index. The count goes down even when the CREATE fails, or when the
    /// gated write fails before its closure runs (then without a CREATE); the
    /// next writer open of the declaring schema recreates the index. A
    /// CREATE that SQLite rejects reports SQLite's own message; an error building
    /// the CREATE reports its own text.
    private func closeIndexWindow(_ declaration: IndexDeclaration) async -> String? {
        let token = UUID()
        var failure: String?
        do {
            failure = try await gatedWrite { backend in
                backend.indexWindowClosesRun.insert(token)
                guard backend.lowerIndexWindowCount(declaration.name) == 0 else { return nil as String? }
                do {
                    backend.runIndexWindowStatement(try SQLiteSchema.createIndex(declaration), token: token)
                    return nil
                } catch {
                    return Self.indexWindowErrorText(error)
                }
            }
        } catch {
            failure = Self.indexWindowErrorText(error)
        }
        if indexWindowClosesRun.remove(token) == nil {
            lowerIndexWindowCount(declaration.name)
        }
        return (indexWindowStatementFailures.removeValue(forKey: token) ?? failure)
            .map { "recreate index \"\(declaration.name)\" failed: " + $0 }
    }

    /// Run a window step's own DROP or CREATE. On failure, record SQLite's own
    /// message under `token` and return false: the gated write's backstop
    /// throws `transactionEnded` when the failure ended the transaction, and
    /// the step reports the recorded message instead.
    @discardableResult
    private func runIndexWindowStatement(_ sql: String, token: UUID) -> Bool {
        var statement = sql
        #if DEBUG
        // The seam (`injectIndexWindowStatementFailure()`) stands in for this
        // statement ending the transaction: SQLite rolls back, then fails.
        if indexWindowStatementFailureInjected {
            indexWindowStatementFailureInjected = false
            statement = "ROLLBACK; DROP TABLE \"injected_window_statement_failure\""
        }
        #endif
        do {
            try connection.exec(statement)
            return true
        } catch {
            indexWindowStatementFailures[token] = connection.lastErrorMessage
            return false
        }
    }

    /// The text of an error other than the window's own statement failing: a
    /// `backendError`'s own text, a `transactionEnded`'s own detail, and any
    /// other error by `String(describing:)`. The first two match the Rust
    /// port's `failure_text`; the rest differ, since Rust renders them by
    /// `Display`. One such error is building the CREATE, as for a predicate
    /// literal that is neither an integer nor text.
    private static func indexWindowErrorText(_ error: any Error) -> String {
        switch error {
        case StorageError.backendError(let underlying): return underlying
        case StorageError.transactionEnded(let detail): return detail
        default: return String(describing: error)
        }
    }

    /// Lower `name`'s open-window count and return what is left.
    @discardableResult
    private func lowerIndexWindowCount(_ name: String) -> Int {
        let remaining = indexWindowCounts[name, default: 1] - 1
        indexWindowCounts[name] = remaining > 0 ? remaining : nil
        return remaining
    }
}
