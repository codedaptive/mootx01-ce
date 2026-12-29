// SnapshotId.swift
//
// The opaque identifier of a snapshot (`SnapshotRegistryOps`).

import Foundation

/// Opaque identifier for a snapshot. String-typed for cross-backend
/// portability (SQLite TEXT PK, PostgreSQL TEXT PK, InMemory dict key).
public struct SnapshotId: Sendable, Hashable, CustomStringConvertible {
    public let rawValue: String

    public init(_ rawValue: String) { self.rawValue = rawValue }

    /// Mint a new snapshot id from a UUID.
    public static func mint() -> SnapshotId {
        SnapshotId(UUID().uuidString)
    }

    public var description: String { rawValue }
}
