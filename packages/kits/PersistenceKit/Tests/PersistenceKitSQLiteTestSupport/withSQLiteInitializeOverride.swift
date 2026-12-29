#if DEBUG
@testable internal import EstateEncryption

/// Installs the real test-only seam for this synchronous operation, restoring it on every exit.
///
/// The TaskLocal scope is inherited by child tasks (including async let and task
/// groups), but not by `Task.detached`. Production initialisation is read first;
/// only its refusal decision is overridden, with no fabricated error.
public func withSQLiteInitializeOverride<T>(
    _ seam: SQLiteInitializeOverride,
    operation: () throws -> T
) rethrows -> T {
    try EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam.inner, operation: operation)
}

/// Installs the real test-only seam for this asynchronous operation, restoring it on every exit.
///
/// The TaskLocal scope is inherited by child tasks (including async let and task
/// groups), but not by `Task.detached`. Both the call and its operation closure
/// run on the caller's isolation via `nonisolated(nonsending)`.
/// Production initialisation is read first; only its refusal decision is overridden,
/// with no fabricated error. PersistenceKit's own open maps a refusal to
/// `StorageError.sqliteInitializeFailed(rc:)`.
public nonisolated(nonsending) func withSQLiteInitializeOverride<T>(
    _ seam: SQLiteInitializeOverride,
    operation: nonisolated(nonsending) () async throws -> T
) async rethrows -> T {
    try await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam.inner, operation: operation)
}
#endif
