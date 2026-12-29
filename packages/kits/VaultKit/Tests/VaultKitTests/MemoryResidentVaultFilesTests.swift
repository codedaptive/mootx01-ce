import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

@Suite("MemoryResidentVaultFiles")
struct MemoryResidentVaultFilesTests {
    @Test(arguments: [
        ("a.md", "a.md", "a"),
        ("\u{301}b.md", "\u{301}b.md", "\u{301}b"),
        ("sub/\u{301}c.md", "sub/\u{301}c.md", "sub/\u{301}c"),
    ])
    func visibleMarkdown(path: String, snapshotKey: String, noteKey: String) throws {
        let files = MemoryResidentVaultFiles()
        files.write("body", to: files.vaultURL.appendingPathComponent(path))
        #expect(Set(files.markdownModificationDates().keys) == [snapshotKey])
        #expect(try files.notes(includingPaths: nil).map(\.stableSourceKey) == [noteKey])
    }
}
