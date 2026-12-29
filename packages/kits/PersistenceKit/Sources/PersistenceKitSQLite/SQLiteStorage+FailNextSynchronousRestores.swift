// SQLiteStorage+FailNextSynchronousRestores.swift
//
// Test seam (DEBUG): the next `count` synchronous restores after a relaxed
// bulk-write bracket (its close, its entry rollback, a write's retry of a
// pending restore, or the retry before the connection closes) fail with an injected `backendError` before their PRAGMA
// runs, so tests can reach a pending restore. Reaches tests through
// `@testable import`; production never calls it.

#if DEBUG
extension SQLiteStorage {
    func failNextSynchronousRestores(_ count: Int) async {
        await backend.setSynchronousRestoreFailures(count)
    }
}
#endif
