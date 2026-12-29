#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test(arguments: [EstateOpenPosture.FileState.absent, .empty, .plaintext, .ciphertext],
          [EstateManifest.Encryption.encrypted, .off])
    func refusedManifestFailsBeforeKeyProvision(
        state: EstateOpenPosture.FileState, declared: EstateManifest.Encryption
    ) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try writeDeclaration(for: scratch.record, encryption: declared, format: .current)
        var object = try #require(JSONSerialization.jsonObject(
            with: Data(contentsOf: scratch.record.manifestURL)) as? [String: Any])
        object["unexpected"] = true
        let before = try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
        try before.write(to: scratch.record.manifestURL)
        switch state {
        case .absent: break
        case .empty: try Data().write(to: scratch.record.databaseURL)
        case .plaintext: try Data("SQLite format 3\0".utf8).write(to: scratch.record.databaseURL)
        case .ciphertext: try Data("ciphertext fixture".utf8).write(to: scratch.record.databaseURL)
        }
        let store = RefreshManifestKeyStore()

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        if case .writeFailed(let cause) = outcome {
            if case .unreadableEstateManifest(let url, let detail) = cause as? EstateCatalogError {
                #expect(url == scratch.record.manifestURL)
                #expect(detail == "unknown keys [\"unexpected\"]; a manifest may not carry paths or redirects")
            } else {
                Issue.record("expected unreadableEstateManifest, got \(cause)")
            }
        } else {
            Issue.record("expected writeFailed, got \(outcomeLabel(outcome))")
        }
        #expect(store.provisionCount == 0)
        #expect(store.storedKey(for: scratch.record) == nil)
        #expect(try Data(contentsOf: scratch.record.manifestURL) == before)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }
}
#endif
