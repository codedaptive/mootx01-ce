// NewEstatePostureStartTests.swift
//
// Host start (gate g).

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

// MARK: - Host start (gate g)

@Suite("NewEstatePosture: host start (gate g)")
struct NewEstatePostureStartTests {

    /// Gate g1. A start on a plaintext default estate with no key succeeds and loads
    /// a key without creating one.
    @Test("gate g1: a start on a plaintext default estate succeeds and creates no key")
    func gateG1PlaintextStartCreatesNoKey() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: .plaintext)
                try await withStartedHost(hostConfig(fx, posture: .defaultEstate), items: fx.items) {}
                #expect(try fx.store.loadExistingKey() == nil,
                        "a plaintext start must load a key, never create one")
            }
        }
    }

    /// Gate g2. A start on an encrypted default estate with no key creates the
    /// directory's key. The start is the first point at which the estate needs it.
    @Test("gate g2: a start on an encrypted default estate creates the estate key")
    func gateG2EncryptedStartCreatesKey() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: .encrypted)
                try await withStartedHost(hostConfig(fx, posture: .defaultEstate), items: fx.items) {}
                let key = try #require(try fx.store.loadExistingKey(),
                                       "an encrypted start must create the estate key")
                #expect(key.count == KeychainKeyStore.keyByteCount)
            }
        }
    }

    @Test("off start skips the key store", arguments: [false, true])
    func offPrepareForStartSkipsStore(keyPresent: Bool) async throws {
        try await withPostureFixture { fx in
            let existing = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
            if keyPresent { try fx.store.storeKey(existing) }
            let counter = GateFCustodyFactoryCounter()
            let custody = EstateKeyCustody(service: fx.service, directory: fx.estates) { service, directory in
                counter.recordInvocation()
                return inMemoryKeyStoreFactory(fx.items)(service, directory)
            }
            try custody.prepareForStart(posture: .off)
            #expect(counter.count == 0)
            #expect(try fx.store.loadExistingKey() == (keyPresent ? existing : nil))
        }
    }

    /// Gate g3. A start on a plaintext default estate over an unreadable key fails
    /// loudly, and the unreadable item is left in place. The start must not treat an
    /// unreadable key as no key.
    ///
    /// The custody step reports `StorageError.backendError` with the configured
    /// estates path and the wrong-length reason from `loadExistingKey()` refusing the
    /// 5-byte item. Any other throw could mean the start got past the key step.
    @Test("gate g3: a plaintext start over an unreadable key fails and leaves its one item")
    func gateG3PlaintextStartOverUnreadableKeyFails() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: .plaintext)
                fx.store.plantItem(malformedKeyBytes)
                let host = makeTestHost(
                    config: hostConfig(fx, posture: .defaultEstate),
                    items: fx.items,
                    startInstant: Date(timeIntervalSince1970: 1000),
                    clock: { Date(timeIntervalSince1970: 2000) })
                let thrown = await thrownError { try await host.start() }
                await host.stop()
                guard case .backendError(let underlying)? = thrown as? StorageError else {
                    Issue.record("expected the custody step's StorageError.backendError, got \(String(describing: thrown))")
                    return
                }
                #expect(underlying == "the estate key for \(fx.estates.path) cannot be used: \(malformedItemReason)",
                        "the start must name the estates directory and unreadable key reason, got \(underlying)")
                #expect(fx.items.count(service: fx.service) == 1,
                        "the unreadable item must be left in place")
                #expect(throws: StorageError.backendError(underlying: malformedItemReason),
                        "the unreadable item must retain the key store's wrong-length reason") {
                    _ = try fx.store.loadExistingKey()
                }
            }
        }
    }
}
#endif
