// EstateOpenPosturePendingProbeTests.swift
// The encryption-pending probe reads no key and never prompts.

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
/// The encryption-pending probe asks the Keychain only whether a key item
/// exists: attributes, never data, and it fails rather than prompts. Pins
/// `keyItemExistsQuery`, the one query `encryptionPending` makes.
@Suite("EstateOpenPosture — the encryption-pending probe reads no key and never prompts", .serialized, .scratchDirectory)
struct EstateOpenPosturePendingProbeTests {

    @Test("The pending probe query requests attributes only and forbids user interaction", arguments: [
        MootProductIdentity.Keychain.sharedAccessGroup as String?, nil,
    ])
    func pendingProbeQueryReadsNoDataAndNeverPrompts(accessGroup: String?) throws {
        let query = EstateOpenPosture.keyItemExistsQuery(account: "acct-under-test", accessGroup: accessGroup)
        #expect(query[kSecReturnData as String] == nil, "the probe must never request key bytes")
        #expect(query[kSecReturnRef as String] == nil)
        #expect(query[kSecReturnPersistentRef as String] == nil)
        #expect(query[kSecReturnAttributes as String] as? Bool == true)
        #expect((query[kSecMatchLimit as String] as? String) == (kSecMatchLimitOne as String))
        #expect((query[kSecClass as String] as? String) == (kSecClassGenericPassword as String))
        #expect(query[kSecAttrService as String] as? String == MootProductIdentity.Keychain.estateKeyService)
        #expect(query[kSecAttrAccount as String] as? String == "acct-under-test")
        #expect(query[kSecAttrAccessGroup as String] as? String == accessGroup)
        // The non-deprecated form of kSecUseAuthenticationUIFail: an LAContext
        // that refuses interaction, so a protected item fails with
        // errSecInteractionNotAllowed instead of raising a prompt.
        let context = try #require(query[kSecUseAuthenticationContext as String] as? LAContext)
        #expect(context.interactionNotAllowed)
        #expect(query[kSecUseAuthenticationUI as String] == nil, "no deprecated UI key beside the context")
    }

    @Test("Off and plaintext manifests bypass custody for pending probes", arguments: [
        ("off", false), ("plaintext", false), ("absent", true), ("encrypted", true),
    ])
    func pendingProbeHonorsManifest(manifest: String, expected: Bool) throws {
        let directory = TestScratch.directory.appendingPathComponent("pending-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
        let custody = RecordingEstateCustody()
        try custody.backing.storeKey(Data(repeating: 42, count: 32),
                                     account: KeychainKeyStore.estateAccount(for: record.databaseURL), accessGroup: nil)
        try Data("SQLite format 3\u{0} and a body".utf8).write(to: record.databaseURL)
        if manifest != "absent" {
            let encryption = try #require(EstateManifest.Encryption(rawValue: manifest))
            try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                            encryption: encryption, created: "2026-09-08T00:00:00Z"), to: record)
        }
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: record.databaseURL, registered: true, custody: custody) == expected)
        #expect((custody.calls > 0) == expected)
        custody.reset()
        #expect(try EstateOpenPosture.encryptionPending(for: record, custody: custody) == expected)
        #expect((custody.calls > 0) == expected)
    }

    @Test("Pending probes refuse a foreign-name manifest for every file state", arguments: [
        ("absent", nil),
        ("empty", Data()),
        ("plaintext", Data("SQLite format 3\u{0} and a body".utf8)),
        ("ciphertext", Data(repeating: 0xA7, count: 4096)),
    ] as [(String, Data?)])
    func pendingProbeRefusesAForeignNameManifest(state: String, contents: Data?) throws {
        let directory = TestScratch.directory.appendingPathComponent("pending-foreign-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
        let renamed = EstateRecord(name: "someone-else", directory: directory, kind: .registered)
        let custody = RecordingEstateCustody()
        try custody.backing.storeKey(Data(repeating: 42, count: 32),
                                     account: KeychainKeyStore.estateAccount(for: record.databaseURL), accessGroup: nil)
        try contents?.write(to: record.databaseURL)
        try EstateCatalog.writeManifest(EstateManifest(name: renamed.name, schemaVersion: 1, formatVersion: .current,
                                                        encryption: .encrypted, created: "2026-09-08T00:00:00Z"), to: renamed)
        let calls: [(name: String, run: () throws -> Bool)] = [
            ("URL form", { try EstateOpenPosture.encryptionPending(databaseURL: record.databaseURL, registered: true, custody: custody) }),
            ("record form", { try EstateOpenPosture.encryptionPending(for: record, custody: custody) }),
        ]
        for call in calls {
            let error = #expect(throws: EstateOpenPosture.Error.self, "\(call.name)") { _ = try call.run() }
            guard case .manifestRefused? = error else {
                Issue.record("\(call.name): expected manifestRefused, got \(String(describing: error))")
                continue
            }
        }
        #expect(custody.calls == 0)
        if state == "plaintext" {
            #expect(try EstateOpenPosture.encryptionPending(for: renamed, custody: custody))
        }
    }

    @Test("Off resolution never consults custody", arguments: [false, true])
    func offResolutionDoesNotConsultCustody(keyPresent: Bool) throws {
        let directory = TestScratch.directory.appendingPathComponent("off-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
        let custody = RecordingEstateCustody()
        if keyPresent {
            try custody.backing.storeKey(Data(repeating: 42, count: 32),
                                         account: KeychainKeyStore.estateAccount(for: record.databaseURL), accessGroup: nil)
        }
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                        encryption: .off, created: "2026-09-08T00:00:00Z"), to: record)
        let directOpen = try EstateOpenPosture.resolve(databaseURL: record.databaseURL, registered: true,
                                                        manifest: .off, custody: custody)
        let recordOpen = try EstateOpenPosture.resolve(for: record, custody: custody)
        let direct = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: record.databaseURL, registered: true,
                                                               manifest: .off, custody: custody)
        let fromRecord = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(directOpen.encryption.mode == .off)
        #expect(directOpen.posture == .off)
        #expect(recordOpen.encryption.mode == .off)
        #expect(recordOpen.posture == .off)
        #expect(direct.encryption.mode == .off)
        #expect(direct.posture == .off)
        #expect(direct.keyOrigin == nil)
        #expect(fromRecord.encryption.mode == .off)
        #expect(fromRecord.posture == .off)
        #expect(fromRecord.keyOrigin == nil)
        #expect(custody.calls == 0)
        #expect(custody.backing.itemCount(account: KeychainKeyStore.estateAccount(for: record.databaseURL)) == (keyPresent ? 1 : 0))
    }

    @Test("keyItemExists answers presence and creates nothing", .disabled("R-326: writes the Keychain"))
    func keyItemExistsAnswersPresenceOnly() throws {
        guard EstateOpenPosture.isKeyCustodyAvailable else {
            Issue.record("key custody unavailable on this host; the presence probe was not exercised")
            return
        }
        let dir = TestScratch.directory
            .appendingPathComponent("pending-probe-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let databaseURL = dir.appendingPathComponent("estate.sqlite")
        defer { EstateOpenPosture.disposeKey(databaseURL: databaseURL) }
        let service = MootProductIdentity.Keychain.estateKeyService
        let account = KeychainKeyStore.estateAccount(for: databaseURL)
        // Absent: false in every group, and the probe minted nothing.
        for group in EstateOpenPosture.lookupAccessGroups {
            #expect(try EstateOpenPosture.keyItemExists(account: account, accessGroup: group) == false)
        }
        #expect(keychainItemCount(service: service, account: account) == 0, "the probe must never create a key")
        try Data("SQLite format 3\u{0} and a body".utf8).write(to: databaseURL)
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: true) == false)
        #expect(keychainItemCount(service: service, account: account) == 0, "encryptionPending must never create a key")
        do { _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil) } catch { return }   // Keychain not usable here
        // Present: the no-group probe searches every reachable group, so it
        // sees the item wherever it was minted.
        #expect(try EstateOpenPosture.keyItemExists(account: account, accessGroup: nil))
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: true))
        #expect(keychainItemCount(service: service, account: account) == 1, "still exactly one item")
    }
}
#endif
