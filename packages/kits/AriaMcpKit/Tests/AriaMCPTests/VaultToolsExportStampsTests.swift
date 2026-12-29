import Foundation
import Testing
import VaultKit
@testable import AriaMCP

@Suite struct VaultToolsExportStampsTests {
    @Test(arguments: [
        "../x.md", "a/../b.md", "./a.md", "/abs.md", "a\\b.md",
        "a//b.md", "a/", "", "a//\u{0301}b.md"
    ])
    func escapingPathIsRefusedBeforeIO(path: String) {
        let root = URL(fileURLWithPath: "/nonexistent-\(UUID().uuidString)")
        #expect(throws: VaultKitError.adapterError("manifest stamp path escapes the vault root; stamp refused")) {
            try VaultTools.exportStamps(vaultURL: root, writtenPaths: [path])
        }
    }
}
