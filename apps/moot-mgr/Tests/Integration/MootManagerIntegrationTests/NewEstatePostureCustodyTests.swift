// NewEstatePostureCustodyTests.swift
//
// Custody refusals (gates d, f) and the custody account directory.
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

// MARK: - Custody refusals (gates d, f) and the custody account directory

@Suite("NewEstatePosture: custody refusals (gates d, f) and the refusal text")
struct NewEstatePostureCustodyTests {

    /// Gate d1. With an encrypted default estate and an unreadable key item, the
    /// provision is refused with the key-unavailable error (contract K). The
    /// directory is not created, no `.sqlite` is written, and the item is left in
    /// place, still refused with the wrong-length reason.
    @Test("gate d1: a malformed key item refuses an encrypted provision and keeps its one item")
    func gateD1UnreadableKeyRefusesAndIsUnchanged() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .encrypted)
                    fx.store.plantItem(malformedKeyBytes)
                    let admin = makeAdmin(fx, posture: .defaultEstate)
                    let thrown = await thrownError {
                        _ = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    }
                    #expect(isKeyUnavailable(thrown),
                            "expected estateKeyUnavailable, got \(String(describing: thrown))")
                    #expect(!FileManager.default.fileExists(atPath: fx.estates.path),
                            "a refused create must not create the estates directory")
                    #expect(sqliteFileNames(in: fx.estates).isEmpty,
                            "a refused create must write no .sqlite")
                    #expect(fx.items.count(service: fx.service) == 1,
                            "the malformed item must be left in place")
                    #expect(throws: StorageError.backendError(underlying: malformedItemReason),
                            "the malformed item must retain the key store's wrong-length reason") {
                        _ = try fx.store.loadExistingKey()
                    }
                }
            }
        }
    }

    @Test("gate d3: a plaintext provision admits a malformed key item and keeps it")
    func gateD3MalformedKeyAdmitsPlaintextProvision() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    fx.store.plantItem(malformedKeyBytes)
                    let admin = makeAdmin(fx, posture: .defaultEstate)
                    let result = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    #expect(result.ok)
                    let names = estateFileNames(in: fx.estates)
                    #expect(names.count == 1)
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    #expect(try headerForm(of: file) == .plaintext)
                    #expect(fx.items.count(service: fx.service) == 1,
                            "the malformed item must be left in place")
                    #expect(throws: StorageError.backendError(underlying: malformedItemReason),
                            "the malformed item must retain the key store's wrong-length reason") {
                        _ = try fx.store.loadExistingKey()
                    }
                }
            }
        }
    }

    /// Gate d2. A ciphertext `.sqlite` file in the estates directory, with no key item,
    /// refuses the mint (R-78). No key is created beside an encrypted estate, and the
    /// existing file is untouched.
    @Test("gate d2: a ciphertext estate in the directory with no key item refuses the mint")
    func gateD2CiphertextEstateRefusesMint() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .encrypted)
                    try FileManager.default.createDirectory(at: fx.estates, withIntermediateDirectories: true)
                    let stray = fx.estates.appendingPathComponent("x.sqlite")
                    // 4096 bytes that are not the SQLite header: ciphertext to the scan.
                    let ciphertext = Data(repeating: 0xA5, count: 4096)
                    try ciphertext.write(to: stray)
                    let admin = makeAdmin(fx, posture: .defaultEstate)
                    let thrown = await thrownError {
                        _ = try await admin.provision(provisionRequest(backend: "SQLite"), now: provisionNow)
                    }
                    #expect(isKeyUnavailable(thrown),
                            "expected estateKeyUnavailable, got \(String(describing: thrown))")
                    #expect(sqliteFileNames(in: fx.estates) == ["x.sqlite"],
                            "a refused create must write no .sqlite")
                    #expect(try Data(contentsOf: stray) == ciphertext,
                            "the existing ciphertext must be untouched")
                    #expect(try fx.store.loadExistingKey() == nil,
                            "no key item may be created beside an encrypted estate")
                }
            }
        }
    }

    /// Key custody's account directory (SPEC §16). A link to the estates directory and
    /// the directory itself name one account, and the answer for a directory that does
    /// not exist yet is the answer once it does: the host can mint the key at its start,
    /// before the first create makes the directory. No Keychain is touched.
    @Test("custody names one account directory for every spelling, before and after it exists")
    func keyDirectoryIsOneForEverySpelling() throws {
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-mgr-keydir-\(UUID().uuidString)", isDirectory: true)
        let real = scratch.appendingPathComponent("real", isDirectory: true)
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        let link = scratch.appendingPathComponent("link", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)

        let throughReal = real.appendingPathComponent("estates", isDirectory: true)
        let throughLink = link.appendingPathComponent("estates", isDirectory: true)
        // The account is a hash of the path, so the paths are what must agree.
        let before = EstateKeyCustody.keyDirectory(for: throughReal).path
        #expect(EstateKeyCustody.keyDirectory(for: throughLink).path == before,
                "a link to the directory must name the same account while it does not exist")
        try FileManager.default.createDirectory(at: throughReal, withIntermediateDirectories: true)
        #expect(EstateKeyCustody.keyDirectory(for: throughReal).path == before,
                "making the directory must not change its account")
        #expect(EstateKeyCustody.keyDirectory(for: throughLink).path == before,
                "a link to the directory must name the same account once it exists")
        #expect(EstateKeyCustody.keyDirectory(for: link.appendingPathComponent("estates/../estates")).path == before,
                "a spelling with `..` must name the same account")
    }

    @Test("off create skips the key store", arguments: [false, true])
    func offKeyForNewEstateSkipsStore(keyPresent: Bool) async throws {
        try await withPostureFixture { fx in
            let existing = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
            if keyPresent { try fx.store.storeKey(existing) }
            let counter = GateFCustodyFactoryCounter()
            let custody = EstateKeyCustody(service: fx.service, directory: fx.estates) { service, directory in
                counter.recordInvocation()
                return inMemoryKeyStoreFactory(fx.items)(service, directory)
            }
            #expect(try custody.keyForNewEstate(posture: .off) == nil)
            #expect(counter.count == 0)
            #expect(try fx.store.loadExistingKey() == (keyPresent ? existing : nil))
        }
    }

    /// Gate f. InMemory storage construction succeeds in every `GateFScenario`
    /// without invoking the custody factory or creating the estates directory.
    /// The service retains its one malformed item and the same wrong-length error.
    @Test("gate f: an InMemory provision succeeds under a broken key item and touches nothing",
          arguments: GateFScenario.allCases)
    fileprivate func gateFInMemoryIgnoresBrokenCustody(scenario: GateFScenario) async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: scenario.defaultEncryption)
                fx.store.plantItem(malformedKeyBytes)
                let counter = GateFCustodyFactoryCounter()
                let factory: EstateKeyCustody.KeyStoreFactory = { service, keyDirectory in
                    counter.recordInvocation()
                    return inMemoryKeyStoreFactory(fx.items)(service, keyDirectory)
                }
                let admin = EstateAdmin(
                    estatesDirectory: fx.estates, cacheConfig: .disabled,
                    postureSource: scenario.source, keychainService: fx.service,
                    lifetime: .ephemeral, keyStore: factory)
                _ = try await admin.makeStorage(backend: .inMemory)
                // The factory-not-invoked assertion stands in for byte equality.
                // A custody factory that is never invoked proves no key-item read
                // and no write, which is at least as strong as byte equality. Byte
                // equality cannot be checked here: the in-memory store exposes no
                // raw read of a malformed item, because every read checks its length.
                #expect(counter.count == 0,
                        "an InMemory provision must not invoke the custody factory")
                #expect(fx.items.count(service: fx.service) == 1,
                        "an InMemory provision must leave the service's one item in place")
                #expect(throws: StorageError.backendError(underlying: malformedItemReason),
                        "the malformed item must retain the key store's wrong-length reason") {
                    _ = try fx.store.loadExistingKey()
                }
                #expect(!FileManager.default.fileExists(atPath: fx.estates.path),
                        "an InMemory provision must not create the estates directory")
            }
        }
    }
}
#endif
