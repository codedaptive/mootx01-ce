// SchemaMigrationChainSupport.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
//
// MigrationMachineTests verifies the migration state machine in unit isolation
// (crash convergence, receipt ordering, idempotent resume). The migration chain
// suites (MigrationChainCloseBeforeCopyTests, MigrationChainSourceRetainedTests,
// MigrationChainNoFreshEstateTests) cover the full chain from source quiescence to
// committed outcome, with explicit assertions of the invariants the design mandate
// imposes across every boundary:
//
//   I-A: "never two authorities" — source.close() happens BEFORE
//        copyMainToIncoming(); the event log is the proof.
//
//   I-B: "never a deleted source" — the source file exists on disk at every
//        failure boundary, including after a successful migration.
//
//   I-C: "never a fresh default estate" — the canonical's estate UUID and
//        schema version are identical to the source's; the migrator throws
//        identityMismatch if verifyReadOnlyOpen disagrees.
//
//   I-D: "commits ownership only after authenticated readiness" — the migrator
//        reaches .committed only AFTER verifyReadOnlyOpen (the authenticated
//        identity proof) succeeds; a failed identity check prevents .committed.
//
// Each test documents what regression would make it fail.
//
// BLOCKED paths (require live entitled provider):
//   - Real SQLite PRAGMA integrity_check across the AppGroup boundary
//   - Real WAL checkpoint(TRUNCATE) on a production estate
//   - Real anchor-count verification against a live SQLCipher database
//
// These tests run to the boundary of the injected SourceEstateAccess seam using
// ChainSourceAccess, their test conformer in SchemaMigrationChainFakes.swift. The
// production conformer, CommunitySourceEstateAccess, is not exercised here.
//
// This file holds the shared scratch directory, fixed identities and event log.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Shared scratch directory

/// Removed by `deinit` when the owning test's last reference goes away, so the
/// directory is gone on return, throw and failed `#expect` alike. A class for
/// that reason: a struct has no `deinit`.
final class ChainScratch: Sendable {
    let url: URL
    init() throws {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("macd3b5-chain-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: url, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
    }
    func remove() { try? FileManager.default.removeItem(at: url) }
    deinit { remove() }
}

// MARK: - Fixed test identities

let chainRoot: [UInt8] = [UInt8](repeating: 0xA5, count: 32)
let chainEstateUUID = UUID(uuidString: "CCCCCCCC-0000-4000-8000-000000000001")!
let chainSchemaVersion: UInt64 = 4
let chainAnchorCounts: [String: UInt64] = ["drawers": 17, "kg_facts": 33]
let chainTxnID = UUID(uuidString: "DDDDDDDD-0000-4000-8000-000000000001")!
let chainClock: ProviderClock = { 3_000 }

func chainIdentity() -> CensusIdentity {
    CensusIdentity(
        estateIdentifier: chainEstateUUID,
        schemaVersion: chainSchemaVersion,
        anchorCounts: chainAnchorCounts
    )
}

// MARK: - Shared time-ordered event log

/// A synchronized event log shared by ChainSourceAccess and ChainFileMigration.
///
/// Both fakes write into their own per-seam arrays AND into this shared log,
/// which records every event in the order it was received across both seams.
/// This is the only harness-level mechanism that enables true cross-seam
/// ordering assertions: per-seam arrays alone cannot distinguish whether
/// source.close() preceded files.copyMainToIncoming() because the arrays
/// are populated independently, not interleaved.
final class SharedEventLog: @unchecked Sendable {
    private let lock = NSLock()
    private(set) var events: [String] = []

    func record(_ event: String) {
        lock.lock()
        events.append(event)
        lock.unlock()
    }
}
