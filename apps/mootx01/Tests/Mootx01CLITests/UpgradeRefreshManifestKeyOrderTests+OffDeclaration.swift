#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test(arguments: [
        (EstateOpenPosture.FileState.absent, false), (.empty, false),
        (.plaintext, false), (.ciphertext, false), (.absent, true)
    ])
    func offDeclarationStaysOff(state: EstateOpenPosture.FileState, postgres: Bool) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        let record = postgres ? EstateRecord(name: scratch.record.name, directory: scratch.record.directory,
            backend: .postgresql(connectionString: "postgresql://localhost/test")) : scratch.record
        try writeDeclaration(for: record, encryption: .off, format: .current)
        switch state {
        case .absent: break
        case .empty: try Data().write(to: record.databaseURL)
        case .plaintext: try Data("SQLite format 3\0".utf8).write(to: record.databaseURL)
        case .ciphertext: try Data("ciphertext fixture".utf8).write(to: record.databaseURL)
        }
        let store = RefreshManifestKeyStore()

        let outcome = UpgradeCommand.refreshManifest(
            estate: record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        #expect(outcomeLabel(outcome) == "unchanged")
        #expect(try EstateCatalog.readManifest(of: record).encryption == .off)
        #expect(store.provisionCount == 0)
        #expect(store.storedKey(for: record) == nil)
        #expect(!FileManager.default.fileExists(atPath: record.directory.appendingPathComponent("db.key").path))
    }
}
#endif
