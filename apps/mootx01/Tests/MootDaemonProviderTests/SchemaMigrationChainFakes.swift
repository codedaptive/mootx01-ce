// SchemaMigrationChainFakes.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
//
// The chain's SourceEstateAccess and FileMigrationAuthority fakes. Both write
// into SharedEventLog (SchemaMigrationChainSupport.swift).

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// MARK: - Chain-specific source-access fake with ordered event log

/// A SourceEstateAccess fake that records the full event sequence both in its
/// own per-seam log and in the shared time-ordered log. The crash-injection
/// mechanism from EstateConvergenceFakes.swift is intentionally absent here — these
/// tests assert ORDERING, not crash recovery (crash convergence is already
/// proven in MigrationMachineTests).
final class ChainSourceAccess: SourceEstateAccess, @unchecked Sendable {
    private let lock = NSLock()
    private let sharedLog: SharedEventLog
    private(set) var events: [String] = []
    /// When non-nil, verifyReadOnlyOpen returns a MISMATCHED identity — used
    /// to verify that the migrator throws identityMismatch before committing.
    var mismatchedIdentity: CensusIdentity?

    init(sharedLog: SharedEventLog) {
        self.sharedLog = sharedLog
    }

    private func record(_ event: String) {
        lock.lock()
        events.append(event)
        lock.unlock()
        // Write to the shared log AFTER releasing the per-seam lock to avoid
        // nested lock acquisition. The migrator is sequential so ordering is
        // preserved without holding both locks simultaneously.
        sharedLog.record(event)
    }

    func openExclusive() async throws { record("open-exclusive") }
    func checkpointTruncate() async throws { record("checkpoint-truncate") }
    func verifyEmptyWAL() async throws { record("verify-empty-wal") }
    func readIdentity() async throws -> CensusIdentity {
        record("read-identity")
        return chainIdentity()
    }
    func close() async throws { record("close") }
    func verifyReadOnlyOpen(destination: URL) async throws -> CensusIdentity {
        record("verify-read-only-open")
        if let bad = mismatchedIdentity { return bad }
        return chainIdentity()
    }
}

// MARK: - Chain-specific file-migration fake

/// A FileMigrationAuthority fake that performs real file operations on a
/// scratch directory so the on-disk invariants (source exists, canonical UUID)
/// can be verified directly. Records operations in its own per-seam log and
/// in the shared time-ordered log to enable cross-seam ordering assertions.
final class ChainFileMigration: FileMigrationAuthority, @unchecked Sendable {
    private let lock = NSLock()
    private let sharedLog: SharedEventLog
    private(set) var events: [String] = []

    init(sharedLog: SharedEventLog) {
        self.sharedLog = sharedLog
    }

    private func record(_ event: String) {
        lock.lock()
        events.append(event)
        lock.unlock()
        // Write to the shared log AFTER releasing the per-seam lock; see
        // ChainSourceAccess.record() for the rationale.
        sharedLog.record(event)
    }

    func copyMainToIncoming(source: URL, incoming: URL) async throws -> String {
        record("copy-main-to-incoming")
        let data = try Data(contentsOf: source)
        try FileManager.default.createDirectory(
            at: incoming.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try data.write(to: incoming)
        return hexDigest(of: data)
    }

    func digestOf(url: URL) async throws -> String {
        let data = try Data(contentsOf: url)
        return hexDigest(of: data)
    }

    func atomicRenameIntoCanonical(incoming: URL, canonical: URL) async throws {
        record("atomic-rename-into-canonical")
        try FileManager.default.createDirectory(
            at: canonical.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        _ = try? FileManager.default.removeItem(at: canonical)
        try FileManager.default.moveItem(at: incoming, to: canonical)
    }

    func quarantineCanonical(canonical: URL, quarantineDirectory: URL) async throws {
        record("quarantine-canonical")
        try FileManager.default.createDirectory(
            at: quarantineDirectory, withIntermediateDirectories: true
        )
        try FileManager.default.moveItem(
            at: canonical,
            to: quarantineDirectory.appendingPathComponent(canonical.lastPathComponent)
        )
    }

    func preserveBackup(source: URL, backupDirectory: URL) async throws {
        record("preserve-backup")
        try FileManager.default.createDirectory(
            at: backupDirectory, withIntermediateDirectories: true
        )
        let destination = backupDirectory.appendingPathComponent(source.lastPathComponent)
        _ = try? FileManager.default.removeItem(at: destination)
        try FileManager.default.copyItem(at: source, to: destination)
    }

    private func hexDigest(of data: Data) -> String {
        SHA256.hash([UInt8](data)).map { String(format: "%02x", $0) }.joined()
    }
}
