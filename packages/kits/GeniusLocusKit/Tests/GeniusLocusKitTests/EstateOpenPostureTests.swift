// EstateOpenPostureTests.swift
//
// The shared open decision and the key custody beneath it. The behavioural
// rule under test is "do not force the flip": an existing plaintext estate
// must keep opening, because migration is user-initiated through
// `mootx01 upgrade`. A regression here does not fail loudly — it locks someone
// out of their own estate — so each branch is asserted separately.
//
// Posture and custody tests use an isolated in-memory custody (S-324, R-326).
// The two tests that exercise real Keychain writes are disabled under R-326.
//
// Every test drives the twenty-row plaintext fixture or a temp file. The real
// estate and the machine's catalog are never opened, read, or referenced.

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

@Suite("EstateOpenPosture — new, ciphertext, plaintext and transient paths, and key custody", .scratchDirectory)
struct EstateOpenPostureTests {

    // MARK: - Helpers

    func makeTempDirectory() throws -> URL {
        let directory = TestScratch.directory
            .appendingPathComponent("estate-posture-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    func cleanup(_ directory: URL) {
        try? FileManager.default.removeItem(at: directory)
    }

    /// A registered record over a scratch directory: `estate.sqlite` inside it,
    /// no manifest unless a test writes one.
    func registeredRecord(in directory: URL, name: String = "scratch") -> EstateRecord {
        EstateRecord(name: name, directory: directory.appendingPathComponent(name, isDirectory: true))
    }

    /// Open the estate through a config and count its drawers. Exercises the real
    /// SQLite/SQLCipher path, so a wrong key surfaces as a thrown error.
    func drawerCount(of configuration: EstateConfiguration, now: Date) async throws -> Int {
        try await TwentyRowEstateFixture.drawerCount(of: configuration, now: now)
    }

    func ciphertextBytes(seed: Int) -> Data {
        // A SQLCipher database encrypts page 1 including the header, so its first
        // 16 bytes are indistinguishable from random; deterministic non-magic
        // bytes are a faithful stand-in.
        var bytes = Data(count: 4096)
        bytes.withUnsafeMutableBytes { buffer in
            for index in 0..<buffer.count { buffer[index] = UInt8((index * seed + 11) % 251) &+ 1 }
        }
        return bytes
    }

    /// The bytes written into the aside. The guard only checks that the aside
    /// exists, so these bytes exist to prove the refusal leaves it untouched; they
    /// are the fixture's own plaintext bytes.
    func plaintextAsideBytes() -> Data {
        Data("SQLite format 3\u{0} and a body".utf8)
    }

    /// The record's own manifest, written the way the catalog writes it, declaring
    /// `encryption`. The write creates the record's directory.
    func writeDeclaration(_ encryption: EstateManifest.Encryption, for record: EstateRecord) throws {
        try EstateCatalog.writeManifest(EstateManifest(
            name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: encryption, created: "2026-09-08T00:00:00Z"), to: record)
    }

    /// The refusal text the shared contract gives for `record`, with the database and
    /// manifest paths as the Swift port prints them.
    func encryptedManifestWithoutKeyText(for record: EstateRecord) -> String {
        "the estate at \(record.databaseURL.path) cannot be opened: its manifest \(record.manifestURL.path) "
            + "declares it encrypted, but its database file holds no data and no key was ever made for it. "
            + "An estate left this way was created manifest-first, before its key. MOOTx01 will not make a key "
            + "for an estate whose manifest already declares encryption. The estate holds no data: remove it and create it again."
    }

    /// Count this path's in-memory custody items across all access groups.
    func estateKeyItemCount(for databaseURL: URL, custody: InMemoryEstateKeyCustody) -> Int {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return custody.itemCount(account: KeychainKeyStore.estateAccount(for: databaseURL))
        #else
        return 0
        #endif
    }

    /// Probe whether the in-memory custody can mint an estate key on this platform.
    private func keychainUsableHere(custody: InMemoryEstateKeyCustody) -> Bool {
        guard EstateOpenPosture.isKeyCustodyAvailable else { return false }
        let probe = TestScratch.directory
            .appendingPathComponent("open-posture-probe-\(UUID().uuidString)/estate.sqlite")
        return (try? EstateOpenPosture.provideKey(databaseURL: probe, manifest: nil, custody: custody)) != nil
    }

    /// Report a known issue when the in-memory custody probe cannot run.
    func keychainUsableOrNoted(_ what: String, custody: InMemoryEstateKeyCustody) -> Bool {
        if keychainUsableHere(custody: custody) { return true }
        withKnownIssue("Key custody unavailable on this runner; \(what) was not exercised") {
            Issue.record("skipped: no usable key custody")
        }
        return false
    }

    /// Check the encrypted-manifest refusal case and its paths, then return its
    /// description. If `run` returns, the text shows that unexpected outcome.
    func thrownDescription(for record: EstateRecord, _ run: () throws -> String) -> String {
        do {
            let value = try run()
            return "no error: \(value)"
        } catch {
            if case let EstateOpenPosture.Error.encryptedManifestWithoutKey(database, manifest) = error {
                #expect(database == record.databaseURL, "the refusal names the estate's database")
                #expect(manifest == record.manifestURL, "the refusal names the estate's own manifest")
            } else {
                Issue.record("expected encryptedManifestWithoutKey, got \(error)")
            }
            return String(describing: error)
        }
    }
}

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
/// Count live login-Keychain items for one service and account, failing
/// immediately instead of blocking on a Keychain prompt when the test binary
/// lacks the shared-access-group entitlement.
func keychainItemCount(service: String, account: String) -> Int {
    let authContext = LAContext()
    authContext.interactionNotAllowed = true
    let query: [CFString: Any] = [
        kSecClass: kSecClassGenericPassword,
        kSecAttrService: service,
        kSecAttrAccount: account,
        kSecMatchLimit: kSecMatchLimitAll,
        kSecReturnAttributes: true,
        kSecUseAuthenticationContext: authContext,
    ]
    var result: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &result)
    guard status == errSecSuccess, let items = result as? [[CFString: Any]] else { return 0 }
    return items.count
}
#endif
