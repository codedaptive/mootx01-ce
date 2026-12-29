// EstateBackendKind.swift
//
// Codable wire shape for the moot-mgr ADMIN PLANE, reached only through the gated
// control surface (HTTPReadAPI.applyControl). Metadata only; no rung/memory content.

import Foundation
import GeniusLocusKit

// MARK: - EstateBackendKind

/// The storage backend an admin client requests for a new estate.
///
/// Maps to a PersistenceKit `BackendConfiguration` the admin engine constructs.
/// `inMemory` is volatile and suits
/// tests and scratch estates. `sqlite` is durable and suits real estates.
/// PostgreSQL is not offered: it needs Keychain-held credentials, which the admin
/// engine does not handle. MOOT_MGR_SPEC §16, Backends lists only InMemory and SQLite.
public enum EstateBackendKind: String, Codable, Sendable, Equatable, CaseIterable {
    /// Volatile in-memory backend — data is lost on process exit.
    case inMemory = "InMemory"
    /// Durable SQLite file backend.
    case sqlite = "SQLite"
}
