// SourceDatabaseRefusal.swift
//
// The error EstateAdmin throws when a source database is not new or cannot be classified.

/// A database that is not new, or cannot be classified, refused before any store opens
/// on it; on SQLite, before any storage is built over it. HTTPReadAPI's generic catch renders it as
/// `estate operation failed: <reason>`, the same as Rust's `AdminError::EngineFailure`.
struct SourceDatabaseRefusal: Error, Equatable, CustomStringConvertible {
    let reason: String
    var description: String { reason }
}
