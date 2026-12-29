import Testing
import Foundation
@testable import VaultKit

extension ObsidianAdapterDiskTests {

    @Test("fromIR accepts legitimate non-symlink export and writes correctly")
    func fromIRAcceptsLegitimateExport() throws {
        // Baseline: a normal export to a clean vault directory must succeed.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        try ObsidianAdapter().fromIR(
            [NoteIR(stableSourceKey: "Wing/Room/note",
                    body: [Block(kind: "markdown", text: "hello")])],
            to: vault)

        let expected = vault.appendingPathComponent("Wing/Room/note.md")
        #expect(FileManager.default.fileExists(atPath: expected.path),
                "legitimate export must create the note file inside the vault")
        let content = try String(contentsOf: expected, encoding: .utf8)
        #expect(content.contains("hello"), "exported note must contain the body text")
    }

    @Test("fromIR accepts legitimate nested paths and writes them correctly")
    func fromIRAcceptsLegitimateNestedPaths() throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let notes = [
            NoteIR(stableSourceKey: "Wing/Room/my-note",
                   body: [Block(kind: "markdown", text: "# Note")]),
            NoteIR(stableSourceKey: "root-note",
                   body: [Block(kind: "markdown", text: "# Root")]),
        ]
        // Must not throw; the containment gate must not block safe paths.
        try ObsidianAdapter().fromIR(notes, to: vault)
        #expect(FileManager.default.fileExists(
            atPath: vault.appendingPathComponent("Wing/Room/my-note.md").path),
                "nested note must be written inside the vault")
        #expect(FileManager.default.fileExists(
            atPath: vault.appendingPathComponent("root-note.md").path),
                "root-level note must be written inside the vault")
        // Index files should also be present.
        #expect(FileManager.default.fileExists(
            atPath: vault.appendingPathComponent("Wing/Room/index.md").path),
                "index for nested folder must be written inside the vault")
    }

    // MARK: - OKF default-mode (pureObsidianLinks = false)

    @Test("OKF default: emitted note carries type: frontmatter key derived from kind")
    func okfDefaultEmitsTypeKey() throws {
        let source = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: source)
            try? FileManager.default.removeItem(at: dest)
        }

        try write(
            """
            ---
            room: research
            ---
            Body text.
            """,
            to: source.appendingPathComponent("Note.md")
        )

        let adapter = ObsidianAdapter() // default mode
        let notes = try adapter.toIR(vaultURL: source)
        try adapter.fromIR(notes, to: dest)

        // Read back the emitted file.
        let emitted = try String(contentsOf: dest.appendingPathComponent("Note.md"), encoding: .utf8)
        #expect(emitted.contains("type: Note"), "OKF type: key must be present")
    }

    @Test("OKF default: emitted note carries frontmatter tags: array when tags present")
    func okfDefaultEmitsFrontmatterTags() throws {
        let vault = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: vault)
            try? FileManager.default.removeItem(at: dest)
        }

        try write(
            """
            ---
            room: notes
            ---
            A tagged note. #swift #testing
            """,
            to: vault.appendingPathComponent("Tagged.md")
        )

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: vault)
        try adapter.fromIR(notes, to: dest)

        let emitted = try String(contentsOf: dest.appendingPathComponent("Tagged.md"), encoding: .utf8)
        #expect(emitted.contains("tags:"), "frontmatter tags: key must be emitted")
        #expect(emitted.contains("swift"), "swift tag must appear in frontmatter tags")
        #expect(emitted.contains("testing"), "testing tag must appear in frontmatter tags")
    }

    @Test("OKF default: every emitted note file carries a type: frontmatter key (OKF validity)")
    func okfValidityEveryNoteHasTypeKey() throws {
        let source = makeTempVault()
        let dest = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: source)
            try? FileManager.default.removeItem(at: dest)
        }

        try write("---\nroom: a\n---\nAlpha body.", to: source.appendingPathComponent("Alpha.md"))
        try write("---\nroom: b\n---\nBeta body.", to: source.appendingPathComponent("Folder/Beta.md"))

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: source)
        try adapter.fromIR(notes, to: dest)

        // Every .md file that is NOT an index must carry type:.
        let fm = FileManager.default
        guard let enumerator = fm.enumerator(at: dest, includingPropertiesForKeys: nil, options: [.skipsHiddenFiles]) else {
            Issue.record("could not enumerate dest vault"); return
        }
        var checkedCount = 0
        for case let fileURL as URL in enumerator where fileURL.pathExtension == "md" {
            let name = fileURL.deletingPathExtension().lastPathComponent
            if name == "index" || name == "log" { continue } // OKF nav files
            let content = try String(contentsOf: fileURL, encoding: .utf8)
            #expect(content.contains("type:"), "every note file must carry type: (OKF required field) — failed for \(fileURL.lastPathComponent)")
            checkedCount += 1
        }
        #expect(checkedCount == 2, "expected exactly 2 non-index note files")
    }
}
