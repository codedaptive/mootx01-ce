// SchemaMigrationChainHarness.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
//
// The harness the migration chain suites build per test: scratch, source estate,
// fakes (SchemaMigrationChainFakes.swift), receipt store and provider lock.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Chain harness

struct ChainHarness {
    let scratch: ChainScratch
    let source: URL
    let canonical: URL
    let incoming: URL
    let backup: URL
    /// Combined time-ordered event log shared by both fakes.
    /// Use for cross-seam ordering assertions (e.g. close-before-copy).
    let sharedLog: SharedEventLog
    let sourceAccess: ChainSourceAccess
    let files: ChainFileMigration
    let receipts: MigrationReceiptStore
    let handle: ProviderLockHandle

    init() throws {
        scratch = try ChainScratch()
        source = scratch.url.appendingPathComponent("legacy/mootx01.sqlite")
        canonical = scratch.url.appendingPathComponent("canonical/estate.sqlite")
        incoming = scratch.url.appendingPathComponent("incoming")
        backup = scratch.url.appendingPathComponent("backup")
        try FileManager.default.createDirectory(
            at: source.deletingLastPathComponent(), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        // Write a distinctive payload so digest comparisons are meaningful.
        try Data("chain-test-estate-bytes-\(chainEstateUUID.uuidString)".utf8).write(to: source)
        sharedLog = SharedEventLog()
        sourceAccess = ChainSourceAccess(sharedLog: sharedLog)
        files = ChainFileMigration(sharedLog: sharedLog)
        receipts = MigrationReceiptStore(
            fileURL: scratch.url.appendingPathComponent("migration-receipt.v1.json")
        )
        handle = try ProviderLock.acquire(
            at: scratch.url.appendingPathComponent("provider.lock"), context: .production
        )
    }

    func migrator() -> DefaultEstateMigrator {
        DefaultEstateMigrator(
            source: sourceAccess, files: files, receipts: receipts,
            lockProof: handle.proof,
            installationRoot: chainRoot,
            transaction: MigrationTransaction(
                transactionIdentifier: chainTxnID,
                sourceClass: .sandboxedPro,
                sourceURL: source, canonicalURL: canonical,
                incomingDirectory: incoming,
                quarantineDirectory: scratch.url.appendingPathComponent("quarantine"),
                backupDirectory: backup,
                grantDigestHex: "beef",
                generations: ProviderGenerations(credential: 1, provider: 1, descriptor: 1),
                staleAccepted: false,
                keyTransition: .escrowedExistingKey,
                grantMaterialURL: nil
            ),
            clock: chainClock
        )
    }

    func teardown() {
        handle.release()
        scratch.remove()
    }
}
