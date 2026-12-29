// SQLiteStorage+WithIndicesDropped.swift
//
// `withIndicesDropped` on the SQLite backend (see `Storage.withIndicesDropped`).
// The window's state and DDL live on the backend
// (SQLiteBackend+IndicesDropped.swift); this file orders the steps and
// decides which error the caller sees.

import PersistenceKit

extension SQLiteStorage {

    /// Refuse first, drop each named index, run `body`, then recreate them
    /// however `body` ended. `body` runs with no backend lock or gate held.
    /// A failed DROP closes the windows already opened and fails with that
    /// DROP's error, followed by the first recreate failure of those closes;
    /// `body` does not run. A failed recreate fails the call, with `body`'s
    /// error appended when `body` failed too; otherwise the result, or the
    /// error, is `body`'s own.
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        let declarations = try await backend.droppableIndices(names)
        var opened: [IndexDeclaration] = []
        for declaration in declarations {
            if let dropFailure = await backend.openIndexWindow(declaration.name) {
                let recreateFailure = await backend.closeIndexWindows(opened)
                throw StorageError.backendError(
                    underlying: "withIndicesDropped: " + dropFailure + (recreateFailure.map { "; " + $0 } ?? ""))
            }
            opened.append(declaration)
        }
        let outcome: Result<T, any Error>
        do {
            outcome = .success(try await body())
        } catch {
            outcome = .failure(error)
        }
        guard let recreateFailure = await backend.closeIndexWindows(opened) else {
            return try outcome.get()
        }
        let detail = "withIndicesDropped: " + recreateFailure
        if case .failure(let blockError) = outcome {
            throw StorageError.backendError(
                underlying: detail + "; the block failed first: " + String(describing: blockError))
        }
        throw StorageError.backendError(underlying: detail)
    }
}
