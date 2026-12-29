// KeychainBudgetGuardTests.swift
// The real-Keychain budget guard for the estate key service (disabled under R-326).

import Foundation
import LocusKitEstateFixture
import MootProductIdentity
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(Security)
import Security
import PersistenceKitSQLite
#endif
#if os(macOS) && canImport(LocalAuthentication)
import LocalAuthentication
#endif
import EstateEncryption   // the R-93 guard's MigrationError, and the harness key file the table's harness rows write

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
/// The real-Keychain budget guard is disabled under R-326.
@Suite("Keychain budget guard — GeniusLocusKitTests must not grow the login Keychain", .serialized, .scratchDirectory)
struct KeychainBudgetGuardTests {
    @Test("provideKey + disposeKey is budget-neutral for the estate key service", .disabled("R-326: writes the Keychain"))
    func mintAndDisposeIsNeutral() throws {
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let dir = TestScratch.directory
            .appendingPathComponent("keychain-budget-guard-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let databaseURL = dir.appendingPathComponent("guard-probe.sqlite")
        let service = MootProductIdentity.Keychain.estateKeyService
        let account = KeychainKeyStore(service: service, estateURL: databaseURL, accessGroup: nil).account
        let before = keychainItemCount(service: service, account: account)
        do { _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil) } catch { return }
        EstateOpenPosture.disposeKey(databaseURL: databaseURL)
        let after = keychainItemCount(service: service, account: account)
        #expect(after == before, "provideKey + disposeKey must be budget-neutral (before=\(before), after=\(after))")
    }
}
#endif
