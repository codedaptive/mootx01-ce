#if os(macOS)
import Foundation
import Testing
import GeniusLocusKitSchemaMigrations
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test(arguments: ["off", "absent", "refused", "pending", "ciphertext", "shortNoManifest",
                      "ciphertextPlaintext", "transientEncrypted"])
    func retireLegacyEncryptionOptOut(declaration: String) throws {
        let scratch = try RefreshManifestScratch(kind: declaration == "transientEncrypted" ? .transient : .registered)
        defer { scratch.tearDown() }
        let record = scratch.record
        switch declaration {
        case "off":
            try writeDeclaration(for: record, encryption: .off, format: .current)
        case "pending":
            // A zero-length manifest has no declaration, but its presence distinguishes retention from deletion.
            try Data().write(to: record.manifestURL)
            try Data("SQLite format 3\u{0} and a body".utf8).write(to: record.databaseURL)
        case "shortNoManifest":
            try Data("SQLi".utf8).write(to: record.databaseURL)
        case "ciphertext", "ciphertextPlaintext":
            try writeDeclaration(for: record, encryption: declaration == "ciphertext" ? .encrypted : .plaintext,
                                 format: .current)
            try Data("ciphertext bytes, not a SQLite header".utf8).write(to: record.databaseURL)
        case "transientEncrypted":
            try writeDeclaration(for: record, encryption: .encrypted, format: .current)
        case "refused":
            try Data("{".utf8).write(to: record.manifestURL)
        default: break
        }
        try Data().write(to: record.legacyEncryptionOptOutURL)
        let before = try refreshManifestBytes(of: record)

        switch declaration {
        case "ciphertext", "shortNoManifest", "ciphertextPlaintext":
            var refreshCalls = 0
            try UpgradeCommand.retireLegacyEncryptionOptOut(
                estate: record, admission: Self.admission, now: Self.now,
                refresh: { _, _, _, _, _ in
                    refreshCalls += 1
                    return .alreadyMatched
                })
            #expect(refreshCalls == 0)
            #expect(FileManager.default.fileExists(atPath: record.legacyEncryptionOptOutURL.path) == (declaration != "ciphertext"))
            #expect(try refreshManifestBytes(of: record) == before)
            return
        case "pending":
            try UpgradeCommand.retireLegacyEncryptionOptOut(
                estate: record, admission: Self.admission, now: Self.now,
                refresh: { _, _, _, _, _ in .pending })
        case "transientEncrypted":
            #expect(throws: UpgradeCommand.StepRefusal.postureRefused(.encryptedDeclaredOnTransientEstate)) {
                try UpgradeCommand.retireLegacyEncryptionOptOut(
                    estate: record, admission: Self.admission, now: Self.now)
            }
        case "refused":
            let error = #expect(throws: EstateCatalogError.self) {
                try UpgradeCommand.retireLegacyEncryptionOptOut(
                    estate: record, admission: Self.admission,
                    now: Self.now)
            }
            if case .unreadableEstateManifest(let url, _) = error {
                #expect(url == record.manifestURL)
            } else {
                Issue.record("expected unreadableEstateManifest, got \(String(describing: error))")
            }
        default:
            try UpgradeCommand.retireLegacyEncryptionOptOut(
                estate: record, admission: Self.admission,
                now: Self.now)
            #expect(!FileManager.default.fileExists(atPath: record.legacyEncryptionOptOutURL.path))
            #expect(try EstateCatalog.readManifest(of: record).encryption == (declaration == "off" ? .off : .plaintext))
            if declaration == "off" {
                #expect(try refreshManifestBytes(of: record) == before)
            }
            return
        }
        #expect(FileManager.default.fileExists(atPath: record.legacyEncryptionOptOutURL.path))
        #expect(try refreshManifestBytes(of: record) == before)
    }
}
#endif
