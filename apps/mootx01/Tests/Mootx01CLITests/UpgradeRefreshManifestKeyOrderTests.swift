#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("upgrade refresh manifest key order", .serialized)
struct UpgradeRefreshManifestKeyOrderTests {
    func expectNoClear(_ record: EstateRecord) throws -> Bool {
        let cleared = try UpgradeCommand.clearPlaintextDeclarationBeforeKey(estate: record)
        if cleared { try forbiddenRemover(record) }
        return cleared
    }

    @Test("an empty registered estate gets its key before the encrypted manifest")
    func anEmptyRegisteredEstateGetsItsKeyBeforeTheEncryptedManifest() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try Data().write(to: scratch.record.databaseURL)
        let store = RefreshManifestKeyStore()

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        #expect(store.provisionCount == 1, "the key is provided exactly once")
        #expect(store.manifestsAtProvision.allSatisfy { $0 != .encrypted },
                "the key must be provided before the manifest records Encrypted; on disk at the call: \(store.manifestsAtProvision)")
        guard case .refreshed = outcome else { Issue.record("expected refreshed manifest"); return }
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
        #expect(store.storedKey(for: scratch.record) != nil, "the provided key is held for the estate")
    }

    @Test("a failed key provision refuses the encrypted manifest write")
    func aFailedKeyProvisionRefusesTheEncryptedManifestWrite() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try Data().write(to: scratch.record.databaseURL)
        let before = try refreshManifestBytes(of: scratch.record)
        let store = RefreshManifestKeyStore(refuses: true)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        guard case .keyProvisionFailed(let cause) = outcome else {
            Issue.record("expected retained key provision error"); return
        }
        #expect(cause as? RefreshManifestStubFailure == .provisionRefused)
        #expect(store.provisionCount == 1, "the provider was asked once and refused")
        #expect(store.storedKey(for: scratch.record) == nil, "no key was held")
        #expect(try refreshManifestBytes(of: scratch.record) == before,
                "the manifest bytes on disk must be exactly as found")
    }

    @Test("a ciphertext estate refresh leaves its key and backup record as found")
    func aCiphertextEstateRefreshLeavesItsKeyAndBackupRecordAsFound() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try Data("ciphertext bytes, not a SQLite header".utf8).write(to: scratch.record.databaseURL)
        let key = Data(repeating: 0x07, count: 32)
        let store = RefreshManifestKeyStore()
        store.seed(key, for: scratch.record)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        guard case .refreshed = outcome else { Issue.record("expected refreshed manifest"); return }
        #expect(store.provisionCount == 0, "a ciphertext estate is never asked for a key")
        #expect(store.mintCount == 0, "no key is minted over ciphertext")
        #expect(store.storedKey(for: scratch.record) == key, "the key bytes are unchanged")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
    }

    @Test("a transient empty estate refresh provides no key")
    func aTransientEmptyEstateRefreshProvidesNoKey() throws {
        let scratch = try RefreshManifestScratch(kind: .transient)
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try Data().write(to: scratch.record.databaseURL)
        let store = RefreshManifestKeyStore()

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        #expect(store.provisionCount == 0, "a transient estate is never asked for a key")
        #expect(store.mintCount == 0)
        guard case .refreshed = outcome else { Issue.record("expected refreshed manifest"); return }
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .off,
                "GeniusLocusKit records off for a transient estate with no encrypted declaration")
    }
}
}
#endif
