// SQLiteBackend+SynchronousRestoreFailures.swift
//
// Test seam (DEBUG): the actor-side setter behind
// `SQLiteStorage.failNextSynchronousRestores(_:)`. It sets how many of the
// next synchronous restores fail before their PRAGMA runs.

#if DEBUG
extension SQLiteBackend {
    func setSynchronousRestoreFailures(_ count: Int) {
        synchronousRestoreFailuresInjected = count
    }
}
#endif
