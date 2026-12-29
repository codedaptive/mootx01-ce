import Foundation

// MARK: - Injected seams

/// SQLite-semantic access to the SOURCE estate (and read-only verification of
/// the copied destination). No production conformer exists in this module:
/// the estate stack sits above the frozen package graph. Tests inject
/// adversarial counting/crashing fakes.
public protocol SourceEstateAccess: Sendable {
    /// Open the source EXCLUSIVELY (no other connection may exist).
    func openExclusive() async throws
    /// `PRAGMA wal_checkpoint(TRUNCATE)`.
    func checkpointTruncate() async throws
    /// POSITIVE proof the WAL is empty after the truncating checkpoint —
    /// absence of error is not proof; this call must verify emptiness.
    func verifyEmptyWAL() async throws
    /// Read the estate's identity (UUID, schema, anchor counts) read-only.
    func readIdentity() async throws -> CensusIdentity
    /// Close the source. After this, no open authority exists for it.
    func close() async throws
    /// Open the COPIED database at `destination` read-only (SQLCipher, stable
    /// key account), run integrity verification, and return its identity.
    func verifyReadOnlyOpen(destination: URL) async throws -> CensusIdentity
}
