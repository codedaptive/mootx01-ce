// CommunitySourceEstateAccessReadOnlyOpenRefusalTests.swift
//
// The read-only open at the census source-access seam (R-261 step 2, K-422), Swift port.
// CommunitySourceEstateAccess.verifyReadOnlyOpen(destination:) opens through SQLiteOpen.sqliteOpenV2
// (PersistenceKitSQLite), which forwards to EstateEncryptionMigrator.sqliteOpenV2. A refusal there
// (the process's SQLite failed to initialise) is EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(rc:);
// SQLiteOpen maps it to StorageError.sqliteInitializeFailed(rc:) (PersistenceKit). The test opens a real
// on-disk fixture estate, so it is integration by path (Tests/Integration/).
//
// Vector name, Swift only (the Rust refusal seam is `cfg(any(test, feature = "test-init-seam"))` inside estate-encryption,
// and this crate names no estate-encryption dependency (R-34), so it cannot enable that feature):
//   T2  verifyReadOnlyOpenRefusalPropagatesUnchanged
// T1 (openExclusive) is in Tests/MootCommunityDaemonTests/CommunitySourceEstateAccessOpenRoutingTests.swift.
//
// Run through make:
//
//   make test-one DIR=apps/mootx01 GROUP=integration SWIFT_TEST_ARGS="--filter verifyReadOnlyOpenRefusalPropagatesUnchanged"

import Foundation
import LocusKitEstateFixture
import MootCommunityDaemon
import PersistenceKit
import Testing
@testable import EstateEncryption

/// The refusal the routed opens throw when SQLite's first initialisation failed with rc 21: the
/// `StorageError` that `SQLiteOpen.sqliteOpenV2` produces from `EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(rc: 21)`.
private let refusalRC21: StorageError = .sqliteInitializeFailed(rc: 21)

/// A printable form of what a call threw, or a note that nothing was thrown.
private func describeThrown(_ thrown: (any Error)?) -> String {
    thrown.map { String(describing: $0) } ?? "no error (the call returned)"
}

/// T2. With SQLite's first initialisation recorded as failed (seam result 21), `verifyReadOnlyOpen(destination:)`
/// on an existing estate throws `StorageError.sqliteInitializeFailed(rc: 21)` (the routed form of
/// `MigrationError.sqliteInitializeFailed(rc: 21)`, with its rc carried unchanged), and the seam's
/// initialiser runs once.
@Test("T2: verifyReadOnlyOpen() refused by a failed SQLite initialisation throws sqliteInitializeFailed(rc: 21) unchanged")
func verifyReadOnlyOpenRefusalPropagatesUnchanged() async throws {
    let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
    defer { TwentyRowEstateFixture.cleanup(manifest) }

    let access = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
    let seam = EstateEncryptionMigrator.SQLiteInitializeOverride { 21 }
    var thrown: (any Error)?
    do {
        _ = try await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam) {
            try await access.verifyReadOnlyOpen(destination: manifest.estateURL)
        }
    } catch {
        thrown = error
    }
    #expect(
        thrown as? StorageError == refusalRC21,
        "verifyReadOnlyOpen under a failed initialisation: thrown \(describeThrown(thrown))")
    #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
}
