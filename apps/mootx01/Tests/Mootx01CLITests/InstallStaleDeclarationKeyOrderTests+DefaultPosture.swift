#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.InstallStaleDeclarationKeyOrderTests {
    @Test(arguments: [
        (EstateOpenPosture.FileState.absent, "off"), (.empty, "off"),
        (.absent, "refused"), (.empty, "refused"), (.absent, "none"),
        (.absent, "plaintext")
    ])
    func defaultEstatePosture(state: EstateOpenPosture.FileState, declaration: String) throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        if state == .empty { try Data().write(to: scratch.record.databaseURL) }
        switch declaration {
        case "off": try writeDeclaration(for: scratch.record, encryption: .off, format: .current)
        case "none": try FileManager.default.removeItem(at: scratch.record.manifestURL)
        case "refused":
            var object = try #require(JSONSerialization.jsonObject(
                with: Data(contentsOf: scratch.record.manifestURL)) as? [String: Any])
            object["unexpected"] = true
            try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
                .write(to: scratch.record.manifestURL)
        default: break
        }
        let before = try refreshManifestBytes(of: scratch.record)
        let store = StaleDeclarationKeyStore()
        do {
            let line = try InstallCommand.defaultEstatePosture(
                estate: scratch.record, now: Self.now, provideKey: store.provide)
            switch declaration {
            case "off":
                #expect(line == InstallCommand.offDeclarationLine)
            case "plaintext":
                #expect(line == "Estate encryption: a stale --no-encrypt choice was cleared; the new estate will be created ENCRYPTED (the default).")
                #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
                #expect(store.provisionCalls.count == 1)
            case "refused": Issue.record("expected unreadableEstateManifest")
            default: #expect(line == nil)
            }
        } catch {
            if declaration == "refused", case .unreadableEstateManifest(let url, _) = error as? EstateCatalogError {
                #expect(url == scratch.record.manifestURL)
            } else {
                Issue.record("unexpected error: \(error)")
            }
        }
        if declaration != "plaintext" {
            #expect(try refreshManifestBytes(of: scratch.record) == before)
            #expect(store.provisionCalls.isEmpty)
            #expect(store.storedKey(for: scratch.record) == nil)
            #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
        }
    }
}
#endif
