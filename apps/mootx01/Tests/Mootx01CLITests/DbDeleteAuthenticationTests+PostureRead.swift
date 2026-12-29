#if os(macOS)
import Foundation
import PersistenceKit
import Testing
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    @Test(arguments: ["renamed-ciphertext", "renamed-plaintext", "off-plaintext", "off-ciphertext"])
    func readEstateIDRespectsRecordPosture(scenario: String) async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let renamed = scenario.hasPrefix("renamed")
        let plaintext = scenario.hasSuffix("plaintext")
        if renamed { try scratch.catalog.rename("victim", to: "renamed") }
        let record = try #require(scratch.catalog.record(named: renamed ? "renamed" : "victim"))
        var expectedID: UUID?
        if plaintext {
            try FileManager.default.removeItem(at: record.databaseURL)
            expectedID = try await Self.provisionPlaintextEstate(record)
        }
        try EstateCatalog.writeManifest(EstateManifest(
            name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: renamed ? (plaintext ? .plaintext : .encrypted) : .off,
            created: "2026-10-14T00:00:00Z"), to: record)
        let store = TouchRecordingIdentityKeyStore()
        var result: UUID?
        var failure: (any Error)?
        do {
            result = try await DbDeleteCommand.readEstateID(of: record, identityKeyStore: store, now: testNow)
        } catch { failure = error }

        if plaintext {
            #expect(failure == nil)
            #expect(result == expectedID)
        } else if renamed {
            let postureError = try #require(failure as? EstateOpenPosture.Error)
            if case .encryptedEstateKeyMissing(let url, _) = postureError {
                #expect(url == record.databaseURL)
            } else {
                Issue.record("expected encryptedEstateKeyMissing, got \(postureError)")
            }
        } else {
            #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .ciphertext)
            if case .encryptedEstateKeyMissing = failure as? EstateOpenPosture.Error {
                Issue.record("off ciphertext must not require an encryption key")
            }
            if case .backendUnavailable(let reason) = failure as? StorageError {
                #expect(reason.contains(record.databaseURL.path))
            } else {
                Issue.record("expected backendUnavailable, got \(String(describing: failure))")
            }
            #expect(result == nil)
        }
        #expect(store.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: record.directory.appendingPathComponent("db.key").path))
    }
}
#endif
