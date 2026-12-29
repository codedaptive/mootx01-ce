import Foundation
import Testing
@testable import VaultKit

/// Swift twin of `rust/tests/integration/obsidian_adapter_withholding.rs`: a
/// withheld vault-relative path stays untouched even when it is a folder's index path
/// or a symlink to a file outside the vault.
@Suite struct ObsidianAdapterWithholdingTests {
    @Test func heldNoteAtFolderIndexPathKeepsItsBytes() throws {
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-withhold-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: vault) }
        let heldIndex = vault.appendingPathComponent("Wing/index.md")
        try FileManager.default.createDirectory(
            at: heldIndex.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("user's own index note".utf8).write(to: heldIndex)
        let notes = [
            NoteIR(stableSourceKey: "Wing/index", body: [Block(text: "rendered")]),
            NoteIR(stableSourceKey: "Wing/kept", body: [Block(text: "kept body")]),
            NoteIR(stableSourceKey: "Other/note", body: [Block(text: "other")]),
        ]

        try ObsidianAdapter().fromIR(notes, to: vault, progress: nil, withholding: ["Wing/index.md"])

        #expect(try Data(contentsOf: heldIndex) == Data("user's own index note".utf8))
        #expect(FileManager.default.fileExists(atPath: vault.appendingPathComponent("Wing/kept.md").path))
        #expect(try String(contentsOf: vault.appendingPathComponent("Other/index.md"), encoding: .utf8)
            == "# Index\n\n- [note](note.md)\n")
    }

    @Test func symlinkAtHeldPathIsLeftAlone() throws {
        let base = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-withhold-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: base) }
        let vault = base.appendingPathComponent("vault", isDirectory: true)
        let outside = base.appendingPathComponent("outside.md")
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        try Data("outside".utf8).write(to: outside)
        let link = vault.appendingPathComponent("held.md")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: outside)

        try ObsidianAdapter().fromIR(
            [NoteIR(stableSourceKey: "held", body: [Block(text: "changed")])],
            to: vault, progress: nil, withholding: ["held.md"])

        #expect(try String(contentsOf: outside, encoding: .utf8) == "outside")
        #expect(try link.resourceValues(forKeys: [.isSymbolicLinkKey]).isSymbolicLink == true)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: link.path) == outside.path)
    }
}
