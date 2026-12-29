// PoolReducerError.swift

import Foundation

// ─── PoolReducerError ─────────────────────────────────────────────────────────

/// Errors raised while reconciling the artifact or reducing the pool.
public enum PoolReducerError: Error, Equatable, Sendable {

    /// The table artifact file could not be read or decoded.
    case tableReadFailed(String)

    /// The table artifact could not be seeded, quarantined, or written.
    case tableWriteFailed(String)

    /// The pool directory could not be read.
    case poolDirectoryUnreadable(String)
}
