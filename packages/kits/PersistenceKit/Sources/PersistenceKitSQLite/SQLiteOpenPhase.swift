// SQLiteOpenPhase.swift
//
// The open phase of a storage's connection (PERSISTENCEKIT_SPEC B-35).

/// Which operations a storage's connection accepts yet. Held by `SQLiteBackend`.
enum SQLiteOpenPhase: Sendable, Equatable {
    /// Opened by `SQLiteStorage.init(configuration:)`: fully set up.
    case ordinary
    /// Opened by `admit(configuration:)`: `query_only`, no checkpoint on close, the
    /// writable setup deferred. Reads only; every write, bracket and setup change
    /// is refused until `activate()`.
    case admitted
    /// An admitted storage whose deferred setup has run: behaves as `.ordinary`.
    case activated
    case frozenActivated
}
