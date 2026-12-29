import Testing
import Foundation
@testable import VaultKit

/// Obsidian adapter tests of the pure path, parser and renderer functions
/// (`containedVaultURL`, `render`, link and tag parsing, YAML quoting); none
/// touches the disk. The tests that run the adapter against a temp vault are
/// `ObsidianAdapterDiskTests` in the integration target.
@Suite("ObsidianAdapter")
struct ObsidianAdapterTests {

    @Test("containedVaultURL rejects traversal paths before filesystem access")
    func containedVaultURLRejectsTraversal() {
        let root = URL(fileURLWithPath: "/tmp/vault-root", isDirectory: true)
        let traversalPaths = [
            "../escape.md",
            "notes/../../etc/passwd",
            "/absolute/path.md",
            "~/home/escape.md",
            "~notes.md",
            "~\u{301}notes.md",
            "~/x",
            "folder\\evil.md",
            "a\\\u{301}b.md",
            "a/./b.md",
            "a//b.md",
            "a//\u{301}b.md",
            "a/../\u{301}b.md",
            "/\u{301}notes.md",
            "a/",
            "C:secret.md",
            "safe/C:secret.md",
            "a:b",
            "a:\u{301}b",
        ]
        for path in traversalPaths {
            do {
                _ = try ObsidianAdapter.containedVaultURL(forRelativePath: path, under: root)
                Issue.record("'\(path)' must be rejected with adapterError")
            } catch VaultKitError.adapterError {
                // Expected.
            } catch {
                Issue.record("'\(path)' must be rejected with adapterError, got \(error)")
            }
        }
    }

    @Test("containedVaultURL accepts legitimate relative paths", arguments: [
        ("Wing/Room/note.md", "/tmp/vault-root/Wing/Room/note.md"),
        ("note-at-root.md", "/tmp/vault-root/note-at-root.md"),
        ("A/B/C/deep-note.md", "/tmp/vault-root/A/B/C/deep-note.md"),
        ("index.md", "/tmp/vault-root/index.md"),
        ("a/~b.md", "/tmp/vault-root/a/~b.md"),
        ("a~.md", "/tmp/vault-root/a~.md"),
        ("\u{301}b.md", "/tmp/vault-root/\u{301}b.md"),
    ])
    func containedVaultURLAcceptsLegitimateRelativePaths(path: String, expected: String) throws {
        let root = URL(fileURLWithPath: "/tmp/vault-root", isDirectory: true)
        do {
            let url = try ObsidianAdapter.containedVaultURL(forRelativePath: path, under: root)
            #expect(Array(url.path.unicodeScalars) == Array(expected.unicodeScalars),
                    "'\(path)' must produce the expected URL inside the vault root")
        } catch {
            Issue.record("'\(path)' must be accepted, got \(error)")
        }
    }

    // MARK: - OKF default-mode (pureObsidianLinks = false)

    @Test("OKF default: relationship links are emitted as standard-md [alias](path.md)")
    func okfDefaultEmitsStandardMDLinks() throws {
        // Use the render helper directly: create a NoteIR with links and verify output.
        let alpha = NoteIR(
            stableSourceKey: "Folder/Alpha",
            body: [Block(text: "Body text.")],
            links: [WikiLink(target: "Beta", alias: nil, raw: "Beta")]
        )
        let keyByName = ["Beta": "Folder/Beta"]
        let output = ObsidianAdapter.render(alpha, pureObsidianLinks: false, keyByName: keyByName)
        #expect(output.contains("[Beta](Beta.md)"), "OKF mode must emit standard-md link, got: \(output)")
        #expect(!output.contains("[[Beta]]"), "OKF mode must NOT emit wikilink")
    }

    @Test("pureObsidianLinks=true: relationship links are emitted as [[wikilinks]]")
    func pureObsidianLinksEmitsWikilinks() throws {
        let alpha = NoteIR(
            stableSourceKey: "Folder/Alpha",
            body: [Block(text: "Body text.")],
            links: [WikiLink(target: "Beta", alias: "see beta", raw: "Beta|see beta")]
        )
        let output = ObsidianAdapter.render(alpha, pureObsidianLinks: true)
        #expect(output.contains("[[Beta|see beta]]"), "pure-Obsidian mode must emit wikilink, got: \(output)")
        #expect(!output.contains("[see beta]("), "pure-Obsidian mode must NOT emit standard-md link")
    }

    @Test("pureObsidianLinks=true still emits type: and frontmatter tags:")
    func pureObsidianLinksStillEmitsOKFMeta() throws {
        let note = NoteIR(
            stableSourceKey: "MyNote",
            body: [Block(text: "Body.")],
            tags: ["alpha"]
        )
        let output = ObsidianAdapter.render(note, pureObsidianLinks: true)
        #expect(output.contains("type: Note"), "pureObsidianLinks=true must still emit type:")
        #expect(output.contains("tags:"), "pureObsidianLinks=true must still emit frontmatter tags:")
    }

    // MARK: - okfType mapping

    @Test("okfType: known kinds map to capitalized names")
    func okfTypeMapping() {
        #expect(ObsidianAdapter.okfType(from: "note") == "Note")
        #expect(ObsidianAdapter.okfType(from: "fact") == "Fact")
        #expect(ObsidianAdapter.okfType(from: "journal") == "Journal")
    }

    @Test("okfType: unknown kind is capitalized")
    func okfTypeUnknownKind() {
        #expect(ObsidianAdapter.okfType(from: "flashcard") == "Flashcard")
        #expect(ObsidianAdapter.okfType(from: "task") == "Task")
    }
}
