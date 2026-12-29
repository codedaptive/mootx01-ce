// NewEstatePostureTests.swift
//
// The new-estate posture and key-custody contract (R-298, amending S-209): gates a
// to g, the custody account directory, rule P, and the S-222 gates that pin which
// catalog record decides. This file holds gates a, b, c and e; gates d and f and the custody
// account directory are in NewEstatePostureCustodyTests.swift, the S-222 gates in
// NewEstatePostureNamedDefaultTests.swift, rule P in NewEstatePostureResolutionTests.swift
// and gate g in NewEstatePostureStartTests.swift.
//
// The posture is never inferred from whether a key exists (R-32). The default
// estate is the catalog record named `default`, not the active record (S-222);
// the S-222 gates put another estate at index zero to pin that.
//
// Tests that build an admin or a host share one in-memory database-key items
// collection per fixture, and an unreadable key item is the 5-byte item planted
// in it. The path-only and resolution tests use none.
//
// File form: a plaintext SQLite file begins with the 16 bytes "SQLite format 3"
// and a NUL. An encrypted file (SQLCipher) has an encrypted first page, so those
// bytes are absent. The main database file is read directly. A file shorter than
// 16 bytes is classed as neither form, so a test that expects one of the two
// fails on it rather than passing by accident.
//
// Entry points: gates a and b exercise EstateAdmin.provision; gates c, f and the
// S-222 gates construct storage directly, and host-start gates use
// ResidentHost.start. The catalog uses the kit writer. The refusal text is pinned
// in the unit target's NewEstatePostureTests.swift.
//
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// A fixed creation instant keeps provisioning deterministic.
private let provisionNow = Date(timeIntervalSince1970: 1_765_000_000)

// MARK: - Provision posture (gates a, b, c, e)

@Suite("NewEstatePosture: provision posture (gates a, b, c, e)")
struct NewEstatePostureProvisionTests {

    /// Gate a. With an encrypted default estate, a new SQLite estate is ciphertext
    /// under the directory key, from either posture source. `.encrypted` reads
    /// nothing and is always encrypted, so it must agree with the default source. The
    /// Rust twins are `gate_a_encrypted_posture_writes_ciphertext_default_estate` and
    /// `_encrypted_source`.
    @Test("gate a: an encrypted default estate makes a ciphertext SQLite estate, under either source",
          arguments: [NewEstatePostureSource.defaultEstate, NewEstatePostureSource.encrypted])
    func gateAEncryptedPostureWritesCiphertext(source: NewEstatePostureSource) async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .encrypted)
                    let admin = makeAdmin(fx, posture: source)
                    let result = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    #expect(result.ok)
                    try expectOneCiphertextEstate(fx)
                }
            }
        }
    }

    /// Gate b, first half. With a plaintext default estate and no key, a new SQLite
    /// estate is plaintext, and no key is created. Creating a key here would be the
    /// posture being inferred from custody, which the contract forbids.
    @Test("gate b: a plaintext default estate makes a plaintext SQLite estate and creates no key")
    func gateBPlaintextPostureWritesPlaintextWithoutKey() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    let admin = makeAdmin(fx, posture: .defaultEstate)
                    let result = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    #expect(result.ok)
                    let names = estateFileNames(in: fx.estates)
                    #expect(names.count == 1, "one new estate file expected, found \(names)")
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    #expect(try headerForm(of: file) == .plaintext,
                            "a plaintext default must write the SQLite header")
                    #expect(try fx.store.loadExistingKey() == nil,
                            "a plaintext estate must not create a key")
                }
            }
        }
    }

    @Test("gate b: a plaintext default estate admits a create when an estate key exists")
    func gateBPlaintextPostureAdmitsWhenKeyExists() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    let existing = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
                    try fx.store.storeKey(existing)
                    let counter = GateFCustodyFactoryCounter()
                    let admin = EstateAdmin(
                        estatesDirectory: fx.estates, cacheConfig: .disabled,
                        postureSource: .defaultEstate, keychainService: fx.service,
                        lifetime: .ephemeral, keyStore: { service, directory in
                            counter.recordInvocation()
                            return inMemoryKeyStoreFactory(fx.items)(service, directory)
                        })
                    let result = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    #expect(result.ok)
                    #expect(counter.count == 0)
                    let names = estateFileNames(in: fx.estates)
                    #expect(names.count == 1)
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    #expect(try headerForm(of: file) == .plaintext)
                    #expect(try fx.store.loadExistingKey() == existing,
                            "the existing key must be untouched")
                }
            }
        }
    }

    @Test("gate b: a plaintext create through a link to the estates directory admits an existing key")
    func gateBPlaintextCreateThroughLinkAdmitsWhenKeyExists() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    try FileManager.default.createDirectory(at: fx.estates, withIntermediateDirectories: true)
                    let link = fx.scratch.appendingPathComponent("estates-link", isDirectory: true)
                    try FileManager.default.createSymbolicLink(at: link, withDestinationURL: fx.estates)
                    let real = InMemoryDatabaseKeyStore(
                        service: fx.service, estateURL: EstateKeyCustody.keyDirectory(for: link),
                        items: fx.items)
                    let existing = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
                    try real.storeKey(existing)
                    let admin = makeTestAdmin(
                        estatesDirectory: link,
                        cacheConfig: .disabled,
                        postureSource: .defaultEstate,
                        keychainService: fx.service,
                        items: fx.items)
                    let result = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    #expect(result.ok)
                    let names = estateFileNames(in: fx.estates)
                    #expect(names.count == 1)
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    #expect(try headerForm(of: file) == .plaintext)
                    #expect(try real.loadExistingKey() == existing,
                            "the existing key must be untouched")
                }
            }
        }
    }

    /// Gate c1. With no catalog file, the catalog load fails, so the posture is
    /// encrypted and the new estate is ciphertext.
    @Test("gate c1: no catalog file resolves the posture to encrypted")
    func gateC1NoCatalogWritesCiphertext() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                // No catalog is written at all.
                let admin = makeAdmin(fx, posture: .defaultEstate)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                try expectOneCiphertextEstate(fx)
            }
        }
    }

    /// Gate c2. A catalog whose record named `default` has no estate.json is
    /// unreadable as a posture, so the posture is encrypted (S-222). The catalog
    /// `EstateCatalog.create()` makes holds only that record.
    @Test("gate c2: a catalog whose record named `default` has no estate.json resolves to encrypted")
    func gateC2CatalogWithoutManifestWritesCiphertext() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                _ = try EstateCatalog.create()
                let admin = makeAdmin(fx, posture: .defaultEstate)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                try expectOneCiphertextEstate(fx)
            }
        }
    }

    /// Gate c4. A plaintext manifest does not override the encrypted source. The
    /// `.encrypted` source reads nothing, so the estate is ciphertext.
    @Test("gate c4: a plaintext manifest under the encrypted source still writes ciphertext")
    func gateC4PlaintextManifestUnderEncryptedSourceWritesCiphertext() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: .plaintext)
                let admin = makeAdmin(fx, posture: .encrypted)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                try expectOneCiphertextEstate(fx)
            }
        }
    }

    /// Gate e. An existing plaintext estate in the directory is left byte-identical
    /// by a host start and by encrypted storage construction. It still opens as plaintext.
    /// The encrypted storage must add a new ciphertext estate. Without that check,
    /// the byte comparison alone would pass if storage construction did nothing.
    @Test("gate e: a start and an encrypted provision leave an existing plaintext estate byte-identical")
    func gateEExistingPlaintextEstateIsUntouched() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    // 1. A plaintext estate, made while the default estate is plaintext.
                    try writeDefaultCatalog(encryption: .plaintext)
                    // Kept alive to the end of the test. Its open connection is the
                    // existing estate's connection, which the byte comparison must survive.
                    let plainAdmin = makeAdmin(fx, posture: .defaultEstate)
                    let plain = try await plainAdmin.makeStorage(backend: .sqlite).storage
                    _ = try await hostTestRow(plainAdmin, name: "Plain", kind: .locusOnly, backend: .sqlite, storage: plain)
                    // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                    let plainNames = estateFileNames(in: fx.estates)
                    #expect(plainNames.count == 1, "the plaintext estate must exist first: \(plainNames)")
                    let existing = fx.estates.appendingPathComponent(try #require(plainNames.first))
                    #expect(try headerForm(of: existing) == .plaintext)
                    let before = try Data(contentsOf: existing)

                    // 2. The default estate becomes encrypted. A resident host starts,
                    // then encrypted storage is constructed.
                    try writeDefaultCatalog(encryption: .encrypted)
                    try await withStartedHost(hostConfig(fx, posture: .defaultEstate), items: fx.items) {}
                    let sealedAdmin = makeAdmin(fx, posture: .defaultEstate)
                    _ = try await sealedAdmin.makeStorage(backend: .sqlite)
                    // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.

                    // 3. The existing estate is byte-identical and still opens as
                    // plaintext. The new estate is ciphertext, which shows that the
                    // encrypted storage construction really ran.
                    #expect(try Data(contentsOf: existing) == before,
                            "the existing plaintext estate must not be rewritten")
                    let newNames = estateFileNames(in: fx.estates)
                        .filter { $0 != existing.lastPathComponent }
                    #expect(newNames.count == 1, "the encrypted provision must add one estate file: \(newNames)")
                    let fresh = fx.estates.appendingPathComponent(try #require(newNames.first))
                    #expect(try headerForm(of: fresh) == .ciphertext,
                            "the encrypted provision must write ciphertext")
                    _ = try SQLiteStorage(configuration: EstateConfiguration(
                        estateID: UUID(),
                        backend: .sqlite(url: existing)))
                    let hosted = await plainAdmin.payload().hosted
                    #expect(hosted.count == 1, "the plaintext admin must still host its estate")
                }
            }
        }
    }
}
#endif
