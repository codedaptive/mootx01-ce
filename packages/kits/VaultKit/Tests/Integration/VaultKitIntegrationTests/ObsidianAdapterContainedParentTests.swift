import Foundation
import Testing
@testable import VaultKit

/// The contained-parent tests are twins of `rust/tests/integration/create_contained_parent.rs`.
/// `fromIRWritesLeadingCombiningMarkNames` twins `from_ir_writes_leading_combining_mark_names`
/// in `rust/tests/integration/vault_containment_fields.rs`.
@Suite struct ObsidianAdapterContainedParentTests {
    @Test func fromIRWritesLeadingCombiningMarkNames() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("vaultkit-contained-\(UUID())", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let vault = root.appendingPathComponent("vault", isDirectory: true)
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        let notes = [
            NoteIR(stableSourceKey: "\u{301}b", body: [Block(text: "x")]),
            NoteIR(stableSourceKey: "\u{301}dir/x", body: [Block(text: "x")]),
        ]

        do {
            try ObsidianAdapter().fromIR(notes, to: vault)
        } catch {
            Issue.record("Leading combining mark names must be writable, got \(error)")
        }
        #expect(fm.fileExists(atPath: vault.appendingPathComponent("\u{301}b.md").path))
        #expect(fm.fileExists(atPath: vault.appendingPathComponent("\u{301}dir/x.md").path))
    }

    @Test(arguments: [
        ("link", "", "link/sub/note", "sub"),
        ("dangling", "missing", "dangling/sub/note", "missing"),
    ])
    func refusesEscapingParentBeforeCreatingDirectories(
        testCase: (link: String, target: String, key: String, forbidden: String)
    ) throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("vaultkit-contained-\(UUID())", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let vault = root.appendingPathComponent("vault", isDirectory: true)
        let outside = root.appendingPathComponent("outside", isDirectory: true)
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        try fm.createDirectory(at: outside, withIntermediateDirectories: true)
        let target = testCase.target.isEmpty ? outside : outside.appendingPathComponent(testCase.target)
        try fm.createSymbolicLink(at: vault.appendingPathComponent(testCase.link), withDestinationURL: target)
        let notes = [NoteIR(stableSourceKey: testCase.key, body: [Block(text: "x")])]

        #expect(throws: VaultKitError.adapterError(
            "vault export path resolves outside the vault root after symlink expansion"
        )) {
            try ObsidianAdapter().fromIR(notes, to: vault)
        }
        #expect(!fm.fileExists(atPath: outside.appendingPathComponent(testCase.forbidden).path))
        #expect(try fm.contentsOfDirectory(atPath: outside.path).isEmpty)
    }
}
