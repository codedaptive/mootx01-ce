import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// MARK: - 7. Migration state machine and crash matrix: test doubles
//
// The fakes MigratorHarness (EstateConvergenceSupport.swift) wires into the
// migrator for MigrationMachineTests.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.

/// Counting/crash-injecting source-estate access fake.
final class FakeSourceAccess: SourceEstateAccess, @unchecked Sendable {
    enum CrashPoint: Equatable { case none, checkpoint, emptyWALProof, close, verify }
    private let lock = NSLock()
    var crashAt: CrashPoint = .none
    private(set) var events: [String] = []
    let identityAnswer: CensusIdentity

    init(identity: CensusIdentity) { self.identityAnswer = identity }

    private func record(_ event: String, crash: CrashPoint) throws {
        lock.lock(); defer { lock.unlock() }
        events.append(event)
        if crash != .none && crashAt == crash { throw DaemonProviderError.migrationFault(.injectedFailure) }
    }
    func openExclusive() async throws { try record("open", crash: .none) }
    func checkpointTruncate() async throws { try record("checkpoint", crash: .checkpoint) }
    func verifyEmptyWAL() async throws { try record("empty-wal", crash: .emptyWALProof) }
    func readIdentity() async throws -> CensusIdentity {
        try record("identity", crash: .none)
        return identityAnswer
    }
    func close() async throws { try record("close", crash: .close) }
    func verifyReadOnlyOpen(destination: URL) async throws -> CensusIdentity {
        try record("verify-destination", crash: .verify)
        return identityAnswer
    }
    var recorded: [String] { lock.lock(); defer { lock.unlock() }; return events }
}

/// File-migration fake over a scratch: real file moves, injectable failures,
/// and a structural guarantee there is NO delete primitive to call.
final class FakeFileMigration: FileMigrationAuthority, @unchecked Sendable {
    enum CrashPoint: Equatable { case none, copy, rename, quarantine, backup }
    private let lock = NSLock()
    var crashAt: CrashPoint = .none
    private(set) var events: [String] = []

    private func record(_ event: String, crash: CrashPoint) throws {
        lock.lock(); defer { lock.unlock() }
        events.append(event)
        if crash != .none && crashAt == crash { throw DaemonProviderError.migrationFault(.injectedFailure) }
    }
    func copyMainToIncoming(source: URL, incoming: URL) async throws -> String {
        try record("copy", crash: .copy)
        let data = try Data(contentsOf: source)
        try FileManager.default.createDirectory(
            at: incoming.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try data.write(to: incoming)
        return SHA256.hash([UInt8](data)).map { String(format: "%02x", $0) }.joined()
    }
    func digestOf(url: URL) async throws -> String {
        try record("digest", crash: .none)
        let data = try Data(contentsOf: url)
        return SHA256.hash([UInt8](data)).map { String(format: "%02x", $0) }.joined()
    }
    func atomicRenameIntoCanonical(incoming: URL, canonical: URL) async throws {
        try record("rename", crash: .rename)
        try FileManager.default.createDirectory(
            at: canonical.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        _ = try? FileManager.default.removeItem(at: canonical)
        try FileManager.default.moveItem(at: incoming, to: canonical)
    }
    func quarantineCanonical(canonical: URL, quarantineDirectory: URL) async throws {
        try record("quarantine", crash: .quarantine)
        try FileManager.default.createDirectory(at: quarantineDirectory, withIntermediateDirectories: true)
        try FileManager.default.moveItem(
            at: canonical,
            to: quarantineDirectory.appendingPathComponent(canonical.lastPathComponent)
        )
    }
    func preserveBackup(source: URL, backupDirectory: URL) async throws {
        try record("backup", crash: .backup)
        try FileManager.default.createDirectory(at: backupDirectory, withIntermediateDirectories: true)
        let destination = backupDirectory.appendingPathComponent(source.lastPathComponent)
        _ = try? FileManager.default.removeItem(at: destination)
        try FileManager.default.copyItem(at: source, to: destination)
    }
    var recorded: [String] { lock.lock(); defer { lock.unlock() }; return events }
}

/// A receipt store wrapper that can fail a chosen WRITE — the only way to
/// reach the durable boundary AFTER the atomic rename and BEFORE the receipt
/// is finalized.
final class CrashingReceiptStore: MigrationReceiptPersisting, @unchecked Sendable {
    private let lock = NSLock()
    private let inner: MigrationReceiptStore
    /// Fail the write that would move the receipt to this state.
    var failWriteOfState: MigrationReceipt.State?
    private(set) var writtenStates: [MigrationReceipt.State] = []

    init(inner: MigrationReceiptStore) { self.inner = inner }

    func load() throws -> MigrationReceipt? { try inner.load() }

    func write(_ receipt: MigrationReceipt, lockProof: ProviderLockProof) throws {
        lock.lock()
        let shouldFail = failWriteOfState == receipt.state
        if !shouldFail { writtenStates.append(receipt.state) }
        lock.unlock()
        if shouldFail {
            // The staged receipt is already durable; the rename already
            // happened. This is the crash between rename and finalize.
            throw DaemonProviderError.migrationFault(.injectedFailure)
        }
        try inner.write(receipt, lockProof: lockProof)
    }

    var recordedStates: [MigrationReceipt.State] {
        lock.lock(); defer { lock.unlock() }; return writtenStates
    }
}
