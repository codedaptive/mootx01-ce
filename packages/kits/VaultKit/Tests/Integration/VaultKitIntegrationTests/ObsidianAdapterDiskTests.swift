import Testing
import Foundation
@testable import VaultKit

/// Parsing, export, containment, symlink and round-trip tests for the
/// Obsidian adapter against a real on-disk vault. All filesystem writes are
/// confined to unique temp directories that each test removes.
@Suite("ObsidianAdapter disk")
struct ObsidianAdapterDiskTests {

    @Test("parses frontmatter, wikilinks, tags, and nested folder path")
    func parsesFixture() throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        try write(
            """
            ---
            wing: wing_owner
            room: research
            created: 2024-03-04T05:06:07.000Z
            ---
            A note about [[Organic Chemistry]] and [[Q11173|benzene]].
            Filed under #chemistry and #reference.
            """,
            to: vault.appendingPathComponent("Area/Sub/Carbon.md")
        )

        let adapter = ObsidianAdapter()
        let notes = try adapter.toIR(vaultURL: vault)

        #expect(notes.count == 1)
        let note = try #require(notes.first)
        #expect(note.stableSourceKey == "Area/Sub/Carbon")
        #expect(note.originalPath == "Area/Sub")
        #expect(note.frontmatter["wing"] == "wing_owner")
        #expect(note.frontmatter["room"] == "research")
        #expect(note.originDate?.iso8601 == "2024-03-04T05:06:07.000Z")
        // Two wikilinks, one aliased — parsed by the unified parseAllLinks.
        #expect(note.links.count == 2)
        #expect(note.links.contains(WikiLink(target: "Organic Chemistry", alias: nil, raw: "Organic Chemistry")))
        #expect(note.links.contains(WikiLink(target: "Q11173", alias: "benzene", raw: "Q11173|benzene")))
        // Two tags; the `# heading` form is not a tag.
        #expect(note.tags == ["chemistry", "reference"])
    }

    // MARK: - Vault containment (path-traversal hardening)

    /// Corpus of stableSourceKey values that must fail closed before any directory
    /// is created under the selected vault root.
    @Test("fromIR rejects stableSourceKey path traversal — full corpus")
    func fromIRRejectsPathTraversalCorpus() {
        // Each of these keys would escape the vault root if written naively
        // via appendingPathComponent. The containment gate must fail closed
        // before createDirectory is called, and no file must appear outside
        // the vault root.
        let maliciousKeys = [
            "../escape",                    // single parent traversal
            "notes/../../../escape",        // nested traversal
            "/absolute/escape",             // absolute path
            "~/tilde/escape",               // tilde expansion
            "folder\\backslash",            // Windows separator
            "a//double-slash",              // double slash (empty component)
        ]
        for key in maliciousKeys {
            let vault = makeTempVault()
            defer { try? FileManager.default.removeItem(at: vault) }
            #expect(throws: VaultKitError.self, "key '\(key)' must be rejected by containment gate") {
                try ObsidianAdapter().fromIR(
                    [NoteIR(stableSourceKey: key, body: [Block(kind: "markdown", text: "body")])],
                    to: vault)
            }
        }
    }

    // MARK: - Symlink boundary hardening

    @Test("toIR skips symlinked markdown files — following them could read outside the vault")
    func toIRSkipsSymlinkedMarkdownFiles() throws {
        // Place a legitimate note and a symlink inside the vault. The symlink
        // points outside the vault root to a file the importer must never read.
        let base = makeTempVault()
        let vault = base.appendingPathComponent("vault", isDirectory: true)
        let outside = base.appendingPathComponent("outside-secret.md")
        defer { try? FileManager.default.removeItem(at: base) }

        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        try "EXFILTRATED_SECRET".write(to: outside, atomically: true, encoding: .utf8)
        // Pre-plant a symlink inside the vault pointing to the file outside.
        try FileManager.default.createSymbolicLink(
            at: vault.appendingPathComponent("secret.md"),
            withDestinationURL: outside)
        try write("safe", to: vault.appendingPathComponent("safe.md"))

        let notes = try ObsidianAdapter().toIR(vaultURL: vault)

        // Only the legitimate note must appear; the symlinked file must be skipped.
        #expect(notes.count == 1)
        #expect(notes.first?.stableSourceKey == "safe")
        #expect(notes.first?.flattenedBody == "safe")
    }

    @Test("fromIR rejects a pre-existing symlinked output file and does not follow it")
    func fromIRRejectsSymlinkedOutputFile() throws {
        // Attacker scenario: a symlink is pre-planted at the exact export path
        // (vault/note.md → /tmp/outside.md). The adapter must refuse the write
        // rather than following the link and modifying the target outside the vault.
        let base = makeTempVault()
        let vault = base.appendingPathComponent("vault", isDirectory: true)
        let outside = base.appendingPathComponent("outside.md")
        defer { try? FileManager.default.removeItem(at: base) }

        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        try "original-outside-content".write(to: outside, atomically: true, encoding: .utf8)
        // Pre-plant the symlink at the export target path.
        try FileManager.default.createSymbolicLink(
            at: vault.appendingPathComponent("note.md"),
            withDestinationURL: outside)

        #expect(throws: VaultKitError.self, "fromIR must reject a pre-existing symlinked export path") {
            try ObsidianAdapter().fromIR(
                [NoteIR(stableSourceKey: "note",
                        body: [Block(kind: "markdown", text: "changed")])],
                to: vault)
        }
        // The file outside the vault must be untouched.
        #expect(try String(contentsOf: outside, encoding: .utf8) == "original-outside-content")
    }
}
