import Darwin
import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

/// Swift twin of `rust/tests/integration/import_walk_no_follow.rs`.
@Suite struct ImportWalkNoFollowTests {
    enum Entry: String, CaseIterable, Sendable {
        case regular, outsideSymlink, danglingSymlink
    }

    @Test(arguments: Entry.allCases)
    func toIRSkipsSwappedEntries(_ entry: Entry) throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("vaultkit-walk-\(UUID())")
        let vault = root.appendingPathComponent("vault")
        let nested = vault.appendingPathComponent("Folder")
        let swapped = vault.appendingPathComponent("Swapped.md")
        let outside = root.appendingPathComponent("outside.md")
        defer { try? fm.removeItem(at: root) }

        try fm.createDirectory(at: nested, withIntermediateDirectories: true)
        try "SAFE ROOT".write(to: vault.appendingPathComponent("Safe.md"), atomically: true, encoding: .utf8)
        try "SAFE NESTED".write(to: nested.appendingPathComponent("Nested.md"), atomically: true, encoding: .utf8)
        try "ORIGINAL".write(to: swapped, atomically: true, encoding: .utf8)
        try "OUTSIDE-SECRET".write(to: outside, atomically: true, encoding: .utf8)

        var hookCalled = false
        let notes = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: nil) { url in
            guard url.lastPathComponent == "Swapped.md" else { return }
            hookCalled = true
            guard entry != .regular else { return }
            do {
                try fm.removeItem(at: swapped)
                switch entry {
                case .outsideSymlink:
                    try fm.createSymbolicLink(at: swapped, withDestinationURL: outside)
                case .danglingSymlink:
                    try fm.createSymbolicLink(at: swapped, withDestinationURL: root.appendingPathComponent("missing.md"))
                case .regular:
                    break
                }
            } catch {
                Issue.record("Could not swap entry: \(error)")
            }
        }

        #expect(hookCalled)
        let bodies = Dictionary(uniqueKeysWithValues: notes.map { ($0.stableSourceKey, $0.flattenedBody) })
        if entry == .regular {
            #expect(bodies == ["Folder/Nested": "SAFE NESTED", "Safe": "SAFE ROOT", "Swapped": "ORIGINAL"])
        } else {
            #expect(bodies == ["Folder/Nested": "SAFE NESTED", "Safe": "SAFE ROOT"])
            #expect(!notes.contains { $0.stableSourceKey == "Swapped" })
            #expect(!notes.contains { $0.flattenedBody.contains("OUTSIDE-SECRET") })
        }
    }

    @Test func walkNamesPerScalar() throws {
        let fm = FileManager.default
        let vault = fm.temporaryDirectory.appendingPathComponent("vaultkit-names-\(UUID())")
        defer { try? fm.removeItem(at: vault) }
        try fm.createDirectory(at: vault.appendingPathComponent(".\u{301}dir"), withIntermediateDirectories: true)
        let shared = ["a.md", ".\u{301}hidden.md", ".\u{301}dir/inner.md", "\u{600}.md", "note.md\u{301}", "X.MD"]
        for path in shared + ["index.md.md", "log.md.md"] {
            try "body".write(to: vault.appendingPathComponent(path), atomically: true, encoding: .utf8)
        }

        // Skip leading-dot scalars, require a case-sensitive .md suffix, and skip index/log
        // after stripping all trailing .md suffixes; note keys lose one .md suffix.
        let notes = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: nil) { _ in }
        #expect(notes.map(\.stableSourceKey).sorted() == ["a", "\u{600}"])

        let memory = MemoryResidentVaultFiles()
        for path in shared { memory.write("body", to: memory.vaultURL.appendingPathComponent(path)) }
        #expect(try memory.notes(includingPaths: nil).map(\.stableSourceKey).sorted() == ["a", "\u{600}"])
    }

    @Test func toIRSkipsSwappedFIFO() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("vaultkit-walk-\(UUID())")
        let vault = root.appendingPathComponent("vault")
        let nested = vault.appendingPathComponent("Folder")
        let swapped = vault.appendingPathComponent("Swapped.md")
        defer { try? fm.removeItem(at: root) }

        try fm.createDirectory(at: nested, withIntermediateDirectories: true)
        try "SAFE ROOT".write(to: vault.appendingPathComponent("Safe.md"), atomically: true, encoding: .utf8)
        try "SAFE NESTED".write(to: nested.appendingPathComponent("Nested.md"), atomically: true, encoding: .utf8)
        try "ORIGINAL".write(to: swapped, atomically: true, encoding: .utf8)

        var hookCalled = false
        let notes = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: nil) { url in
            guard url.lastPathComponent == "Swapped.md" else { return }
            hookCalled = true
            do {
                try fm.removeItem(at: swapped)
                #expect(mkfifo(swapped.path, 0o600) == 0)
            } catch {
                Issue.record("Could not swap entry: \(error)")
            }
        }

        #expect(hookCalled)
        let bodies = Dictionary(uniqueKeysWithValues: notes.map { ($0.stableSourceKey, $0.flattenedBody) })
        #expect(bodies == ["Folder/Nested": "SAFE NESTED", "Safe": "SAFE ROOT"])
        #expect(!notes.contains { $0.stableSourceKey == "Swapped" })
    }
}
