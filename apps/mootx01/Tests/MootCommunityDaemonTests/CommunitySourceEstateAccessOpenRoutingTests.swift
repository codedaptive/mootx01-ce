// CommunitySourceEstateAccessOpenRoutingTests.swift
//
// The open routing step at the census source-access seam (R-261 step 2, K-422), Swift port.
// CommunitySourceEstateAccess opens its estate in two places, openExclusive() and
// verifyReadOnlyOpen(destination:). Both open through SQLiteOpen.sqliteOpenV2 (PersistenceKitSQLite),
// which forwards to EstateEncryptionMigrator.sqliteOpenV2. A refusal there (the process's SQLite
// failed to initialise) is EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(rc:); SQLiteOpen
// maps it to StorageError.sqliteInitializeFailed(rc:) (PersistenceKit), and any other error the forward
// throws arrives as StorageError.backendError(underlying:). Nothing is opened, and
// openExclusive() keeps no handle, so the same access object opens again once the seam is gone.
//
// Each open must read the seam before it opens anything. A raw sqlite3_open_v2 call ignores the
// seam, so a test on it sees the call return normally and the seam's initialiser never run.
//
// Vector names. Both vectors are Swift only:
//   T1  openExclusiveRefusalPropagatesUnchanged (this file)
//   T2  verifyReadOnlyOpenRefusalPropagatesUnchanged, in
//       Tests/Integration/MootCommunityDaemonIntegrationTests/CommunitySourceEstateAccessReadOnlyOpenRefusalTests.swift
// Neither vector has a Rust twin: the Rust refusal seam is `cfg(any(test, feature = "test-init-seam"))` inside estate-encryption,
// and this crate names no estate-encryption dependency (R-34), so it cannot enable that feature.
//
// Run through make:
//
//   make test-one DIR=apps/mootx01 SWIFT_TEST_ARGS="--filter openExclusiveRefusalPropagatesUnchanged"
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

/// T1. With SQLite's first initialisation recorded as failed (seam result 21), `openExclusive()` throws
/// `StorageError.sqliteInitializeFailed(rc: 21)`, the routed form of `MigrationError.sqliteInitializeFailed(rc: 21)`,
/// and the seam's initialiser runs once. The refused open keeps no handle: with the seam gone, the same access object opens the estate.
@Test("T1: openExclusive() refused by a failed SQLite initialisation throws sqliteInitializeFailed(rc: 21) unchanged and keeps no handle")
func openExclusiveRefusalPropagatesUnchanged() async throws {
    let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
    defer { TwentyRowEstateFixture.cleanup(manifest) }

    let access = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
    let seam = EstateEncryptionMigrator.SQLiteInitializeOverride { 21 }
    var thrown: (any Error)?
    do {
        try await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam) {
            try await access.openExclusive()
        }
    } catch {
        thrown = error
    }
    #expect(
        thrown as? StorageError == refusalRC21,
        "openExclusive under a failed initialisation: thrown \(describeThrown(thrown))")
    #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")

    // Outside the seam, the same access opens the estate. An open that kept its handle throws alreadyOpen.
    var reopenThrown: (any Error)?
    do {
        try await access.openExclusive()
    } catch {
        reopenThrown = error
    }
    #expect(
        reopenThrown == nil,
        "a second openExclusive with no seam: thrown \(describeThrown(reopenThrown))")

    // close is idempotent and releases any handle still held.
    try await access.close()
}
