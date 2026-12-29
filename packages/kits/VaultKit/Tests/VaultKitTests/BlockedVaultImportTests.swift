import Foundation
import Testing
@testable import VaultKit

@Suite("BlockedVaultImport")
struct BlockedVaultImportTests {
    private let instant = Date(timeIntervalSince1970: 1_750_000_000)

    @Test func blockedImportDefaultsToScreenRejected() {
        let record = BlockedVaultImport(vaultPath: "note.md", detectedAt: instant)
        #expect(record.reason == .screenRejected)
    }
}
