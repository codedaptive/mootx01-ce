import Testing
import Foundation
@testable import VaultKit

extension ObsidianAdapterDiskTests {

    // MARK: - index.md skip rule

    @Test("importer skips index.md files — they are OKF nav, not notes")
    func importerSkipsIndexMd() throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // Write a real note and an index.md alongside it.
        try write(
            "---\nroom: r\n---\nReal note body.",
            to: vault.appendingPathComponent("Folder/RealNote.md")
        )
        try write(
            "# Index\n\n- [RealNote](RealNote.md)\n",
            to: vault.appendingPathComponent("Folder/index.md")
        )

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: vault)
        #expect(notes.count == 1, "index.md must be skipped; only RealNote should import")
        #expect(notes.first?.stableSourceKey == "Folder/RealNote")
    }

    @Test("importer skips log.md files")
    func importerSkipsLogMd() throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        try write("Real body.", to: vault.appendingPathComponent("Real.md"))
        try write("# Log\n\nSome log entry.", to: vault.appendingPathComponent("log.md"))

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: vault)
        #expect(notes.count == 1, "log.md must be skipped")
        #expect(notes.first?.stableSourceKey == "Real")
    }

    @Test("fromIR emits index.md per folder containing notes")
    func fromIREmitsIndexMdPerFolder() throws {
        let source = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: source)
            try? FileManager.default.removeItem(at: dest)
        }

        try write("---\nroom: a\n---\nNote A.", to: source.appendingPathComponent("Folder/NoteA.md"))
        try write("---\nroom: b\n---\nNote B.", to: source.appendingPathComponent("Folder/NoteB.md"))
        try write("---\nroom: r\n---\nRoot note.", to: source.appendingPathComponent("Root.md"))

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: source)
        try adapter.fromIR(notes, to: dest)

        // index.md at root level.
        let rootIndex = dest.appendingPathComponent("index.md")
        #expect(FileManager.default.fileExists(atPath: rootIndex.path), "root index.md must exist")

        // index.md at Folder/ level.
        let folderIndex = dest.appendingPathComponent("Folder/index.md")
        #expect(FileManager.default.fileExists(atPath: folderIndex.path), "Folder/index.md must exist")

        // Folder index must list NoteA and NoteB as standard-md links.
        let folderIndexContent = try String(contentsOf: folderIndex, encoding: .utf8)
        #expect(folderIndexContent.contains("[NoteA](NoteA.md)"), "folder index must link NoteA")
        #expect(folderIndexContent.contains("[NoteB](NoteB.md)"), "folder index must link NoteB")
    }
}
