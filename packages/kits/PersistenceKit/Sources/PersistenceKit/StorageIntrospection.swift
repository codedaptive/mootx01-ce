// StorageIntrospection.swift
//
// DB-layer health statistics protocol. Its value type is StorageStats
// (StorageStats.swift).
//
// moot-mgr uses this surface to read per-estate storage health for
// observed estates and for its own internal stats store. Exposed as
// a distinct protocol (not merged into Storage) so the addition is
// purely additive: existing Storage conformers are not broken, and
// consumers probe capability with `as? StorageIntrospection`.

import Foundation

/// Optional capability extension for `Storage` backends that can report
/// DB-layer health statistics.
///
/// Consumers probe capability with:
/// ```swift
/// if let introspectable = storage as? StorageIntrospection {
///     let stats = try await introspectable.stats(now: Date())
/// }
/// ```
///
/// All three PersistenceKit backends (SQLite, PostgreSQL, InMemory) conform.
/// External conformers and mock backends are not required to conform.
public protocol StorageIntrospection: Sendable {
    /// Capture a point-in-time snapshot of backend health statistics.
    ///
    /// - Parameter now: The timestamp to stamp on the snapshot. Pass
    ///   `Date()` at the call site; never call `Date()` inside the engine.
    /// - Returns: A `StorageStats` value. Fields the backend cannot supply
    ///   are `nil`.
    func stats(now: Date) async throws -> StorageStats
}
