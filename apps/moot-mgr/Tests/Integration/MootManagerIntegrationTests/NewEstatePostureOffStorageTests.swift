#if canImport(Security)
import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

@Suite("NewEstatePosture: off storage")
struct NewEstatePostureOffStorageTests {
    @Test("off or plaintext default creates storage with encryption off without touching custody",
          arguments: [EstateManifest.Encryption.off, .plaintext], [false, true])
    func offOrPlaintextDefaultCreatesStorageWithoutTouchingCustody(
        encryption: EstateManifest.Encryption, keyPresent: Bool
    ) async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: encryption)
                let existing = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
                if keyPresent { try fx.store.storeKey(existing) }
                let counter = GateFCustodyFactoryCounter()
                let factory: EstateKeyCustody.KeyStoreFactory = { service, directory in
                    counter.recordInvocation()
                    return inMemoryKeyStoreFactory(fx.items)(service, directory)
                }
                let admin = EstateAdmin(
                    estatesDirectory: fx.estates, cacheConfig: .disabled,
                    postureSource: .defaultEstate, keychainService: fx.service,
                    lifetime: .ephemeral, keyStore: factory)
                let storage = try await admin.makeStorage(backend: .sqlite).storage
                #expect(storage.configuration.encryptionConfig.mode == .off)
                #expect(storage.configuration.encryptionConfig.keyIdentifier == nil)
                let names = estateFileNames(in: fx.estates)
                #expect(names.count == 1)
                let file = fx.estates.appendingPathComponent(try #require(names.first))
                #expect(try headerForm(of: file) == .plaintext)
                #expect(counter.count == 0)
                #expect(try fx.store.loadExistingKey() == (keyPresent ? existing : nil))
            }
        }
    }
}
#endif
