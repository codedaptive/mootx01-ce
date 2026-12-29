// CommunitySourceEstateAccessCipherCheckTests.swift
// One suite's tests kept whole under the 300-line test rule.
//
// The keyed-open cipher check (K-333) at the census source-access seam.
//
// CommunitySourceEstateAccess keys a raw SQLCipher handle in openExclusive() and in
// verifyReadOnlyOpen(destination:). After each successful PRAGMA key, the handle must prove the
// cipher is active with EstateEncryptionMigrator.requireCipherActive(_:schema:). A refusal throws
// MigrationError.cipherInactive(schema: "main") unwrapped and closes the handle. The byte and
// -wal, -shm and -journal sibling checks are side-effect guards: the seam fakes cipher_status and
// leaves the codec in place, and these opens do not write, so those checks pass with or without
// the check.
//
// RED tests. With the cipherStatusOverride seam at "0", the keyed opens succeed without the check
// after keying, so RED 1 and RED 2 fail on the missing throw. RED 1's reopen also fails without the
// check, with alreadyOpen, because the unchecked open kept its handle.
//
// GREEN controls. With no seam, a keyed openExclusive() and a keyed verifyReadOnlyOpen() succeed on a
// real keyed estate. A RED failure is therefore the refusal, not a broken fixture.
//
// The keyed estate is built outside any seam scope. exportEncryptedCopy calls requireCipherActive
// itself, so building it inside withValue would make the export refuse.
//
// This file does not import SQLite3 or SQLCipher. Byte and sibling checks use Foundation and lstat.
//
// Run through make:
//
//   make test-one DIR=apps/mootx01 SWIFT_TEST_ARGS="--filter CommunitySourceEstateAccessCipherCheckTests"

import Foundation
import LocusKitEstateFixture
import MootCommunityDaemon
import MootDaemonProvider
import Testing
@testable import EstateEncryption

/// The fixed 32-byte key every keyed estate in this suite is written under, and every keyed open supplies.
private let cipherCheckKey = Data(repeating: 0x5A, count: 32)

/// The refusal the keyed-open cipher check must throw for the main schema.
private func cipherInactiveMain() -> EstateEncryptionMigrator.MigrationError {
    .cipherInactive(schema: "main")
}

/// The `-wal`, `-shm` and `-journal` siblings of `url` that exist, by name. The check uses `lstat`
/// rather than `fileExists`, so a dangling link still counts as present.
private func siblingNames(of url: URL) -> Set<String> {
    Set(["-wal", "-shm", "-journal"].filter { suffix in
        var info = stat()
        return lstat(url.path + suffix, &info) == 0
    })
}

/// The path of the keyed copy beside the fixture estate. The export writes it, and the test removes it.
private func keyedCopyURL(beside manifest: TwentyRowEstateFixture.Manifest) -> URL {
    manifest.estateURL.deletingLastPathComponent()
        .appendingPathComponent("keyed-copy.sqlite")
}

@Suite("CommunitySourceEstateAccess keyed-open cipher check (K-333)")
struct CommunitySourceEstateAccessCipherCheckTests {

    /// RED 1. A keyed `openExclusive()` under the seam at "0" throws `cipherInactive(schema: "main")`
    /// unwrapped. The handle the refused open took is closed, so the same access object opens again
    /// with no seam and no `alreadyOpen`. Without the check, that reopen throws `alreadyOpen`, because
    /// the unchecked open kept its handle. The byte and sibling checks are side-effect guards: the seam
    /// fakes cipher_status and leaves the codec in place, and this open does not write, so they pass
    /// with or without the check.
    @Test("K-333 RED 1: a keyed openExclusive() refused for an inactive cipher throws cipherInactive and keeps no handle (byte and sibling checks are side-effect guards)")
    func openExclusiveRefusesInactiveCipherAndLeavesEstateUntouched() async throws {
        let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let copy = keyedCopyURL(beside: manifest)
        defer { EstateEncryptionMigrator.removeDatabase(at: copy) }
        try EstateEncryptionMigrator.exportEncryptedCopy(
            from: manifest.estateURL, to: copy, key: cipherCheckKey)

        let bytesBefore = try Data(contentsOf: copy)
        let siblingsBefore = siblingNames(of: copy)

        let access = CommunitySourceEstateAccess(estateURL: copy, keyBytes: cipherCheckKey)
        defer { try? await access.close() }
        var thrown: (any Error)?
        do {
            try await EstateEncryptionMigrator.$cipherStatusOverride.withValue(
                EstateEncryptionMigrator.CipherStatusOverride(status: "0")
            ) {
                try await access.openExclusive()
            }
        } catch {
            thrown = error
        }
        #expect(
            thrown as? EstateEncryptionMigrator.MigrationError == cipherInactiveMain(),
            "openExclusive under an inactive cipher: thrown \(describeThrown(thrown))")

        let bytesAfter = try Data(contentsOf: copy)
        #expect(bytesAfter == bytesBefore, "the refused openExclusive changed the estate's bytes")
        #expect(
            siblingNames(of: copy) == siblingsBefore,
            "the refused openExclusive changed the -wal, -shm or -journal siblings")

        // The refused open must not have kept a handle: with no seam, the same access object opens again.
        var reopenThrown: (any Error)?
        do {
            try await access.openExclusive()
        } catch {
            reopenThrown = error
        }
        #expect(
            reopenThrown == nil,
            "a second openExclusive with no seam: thrown \(describeThrown(reopenThrown))")
    }

    /// RED 2. A keyed `verifyReadOnlyOpen(destination:)` under the seam at "0" throws
    /// `cipherInactive(schema: "main")` unwrapped. Because it throws, no identity is returned. The
    /// destination byte and sibling checks are side-effect guards: the seam fakes cipher_status and
    /// leaves the codec in place, and this open does not write, so they pass with or without the check.
    @Test("K-333 RED 2: a keyed verifyReadOnlyOpen() refused for an inactive cipher throws cipherInactive (byte and sibling checks are side-effect guards)")
    func verifyReadOnlyOpenRefusesInactiveCipherAndLeavesDestinationUntouched() async throws {
        let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let copy = keyedCopyURL(beside: manifest)
        defer { EstateEncryptionMigrator.removeDatabase(at: copy) }
        try EstateEncryptionMigrator.exportEncryptedCopy(
            from: manifest.estateURL, to: copy, key: cipherCheckKey)

        let bytesBefore = try Data(contentsOf: copy)
        let siblingsBefore = siblingNames(of: copy)

        let access = CommunitySourceEstateAccess(estateURL: copy, keyBytes: cipherCheckKey)
        var thrown: (any Error)?
        do {
            _ = try await EstateEncryptionMigrator.$cipherStatusOverride.withValue(
                EstateEncryptionMigrator.CipherStatusOverride(status: "0")
            ) {
                try await access.verifyReadOnlyOpen(destination: copy)
            }
        } catch {
            thrown = error
        }
        #expect(
            thrown as? EstateEncryptionMigrator.MigrationError == cipherInactiveMain(),
            "verifyReadOnlyOpen under an inactive cipher: thrown \(describeThrown(thrown))")

        let bytesAfter = try Data(contentsOf: copy)
        #expect(bytesAfter == bytesBefore, "the refused verifyReadOnlyOpen changed the destination's bytes")
        #expect(
            siblingNames(of: copy) == siblingsBefore,
            "the refused verifyReadOnlyOpen changed the -wal, -shm or -journal siblings")
    }

    /// Control 1. With no seam, a keyed `openExclusive()` and `readIdentity()` on the keyed copy succeed
    /// and report the same identity as the plaintext source and the fixture's own counts. Then
    /// `close()` releases the handle.
    @Test("K-333 control 1: with no seam, a keyed openExclusive() and readIdentity() succeed on the keyed copy and match the plaintext source")
    func keyedOpenExclusiveAndReadIdentitySucceedWithoutSeam() async throws {
        let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let copy = keyedCopyURL(beside: manifest)
        defer { EstateEncryptionMigrator.removeDatabase(at: copy) }
        try EstateEncryptionMigrator.exportEncryptedCopy(
            from: manifest.estateURL, to: copy, key: cipherCheckKey)

        // The plaintext source's identity is the reference the keyed copy must match.
        let source = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
        defer { try? await source.close() }
        try await source.openExclusive()
        let sourceIdentity = try await source.readIdentity()

        let access = CommunitySourceEstateAccess(estateURL: copy, keyBytes: cipherCheckKey)
        defer { try? await access.close() }
        try await access.openExclusive()
        let identity = try await access.readIdentity()

        #expect(
            identity.estateIdentifier == sourceIdentity.estateIdentifier,
            "the keyed copy must carry the plaintext source's estate UUID")
        #expect(
            identity.schemaVersion == sourceIdentity.schemaVersion,
            "the keyed copy must carry the plaintext source's schema version")
        #expect(
            identity.anchorCounts["drawers"] == UInt64(manifest.drawerCount),
            "drawer count must match the fixture manifest")
        #expect(
            identity.anchorCounts["kg_facts"] == UInt64(manifest.factCount),
            "kg_facts count must match the fixture manifest")
    }

    /// Control 2. With no seam, a keyed `verifyReadOnlyOpen(destination:)` on the keyed copy runs
    /// `integrity_check` and returns the identity the fixture wrote, with the fixture's own counts.
    @Test("K-333 control 2: with no seam, a keyed verifyReadOnlyOpen() on the keyed copy returns the fixture's identity")
    func keyedVerifyReadOnlyOpenReturnsIdentityWithoutSeam() async throws {
        let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let copy = keyedCopyURL(beside: manifest)
        defer { EstateEncryptionMigrator.removeDatabase(at: copy) }
        try EstateEncryptionMigrator.exportEncryptedCopy(
            from: manifest.estateURL, to: copy, key: cipherCheckKey)

        let access = CommunitySourceEstateAccess(estateURL: copy, keyBytes: cipherCheckKey)
        let identity = try await access.verifyReadOnlyOpen(destination: copy)

        #expect(
            identity.anchorCounts["drawers"] == UInt64(manifest.drawerCount),
            "drawer count must match the fixture manifest")
        #expect(
            identity.anchorCounts["kg_facts"] == UInt64(manifest.factCount),
            "kg_facts count must match the fixture manifest")
    }
}
