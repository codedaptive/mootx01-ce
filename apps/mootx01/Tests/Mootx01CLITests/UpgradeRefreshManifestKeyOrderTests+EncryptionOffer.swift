#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test(arguments: [
        (EstateOpenPosture.FileState.plaintext, "none", true),
        (.plaintext, "plaintext", true), (.plaintext, "encrypted", true),
        (.plaintext, "off", false), (.plaintext, "refused", false),
        (.ciphertext, "none", false), (.absent, "none", false), (.empty, "off", false)
    ])
    func encryptionOfferApplies(state: EstateOpenPosture.FileState, declaration: String, expected: Bool) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        switch declaration {
        case "plaintext": try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .current)
        case "encrypted", "refused":
            try writeDeclaration(for: scratch.record, encryption: .encrypted, format: .current)
            if declaration == "refused" {
                var object = try #require(JSONSerialization.jsonObject(
                    with: Data(contentsOf: scratch.record.manifestURL)) as? [String: Any])
                object["unexpected"] = true
                try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
                    .write(to: scratch.record.manifestURL)
            }
        case "off": try writeDeclaration(for: scratch.record, encryption: .off, format: .current)
        default: break
        }
        #expect(UpgradeCommand.encryptionOfferApplies(to: scratch.record, fileState: state) == expected)
    }
}
#endif
