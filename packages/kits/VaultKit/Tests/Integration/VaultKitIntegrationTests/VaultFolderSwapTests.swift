import Foundation
import Testing
@testable import VaultKit

/// Swift twin of `rust/tests/integration/vault_folder_swap.rs`.
@Suite final class VaultFolderSwapTests {
    let fm = FileManager.default
    let root: URL
    let vault: URL
    let outside: URL

    init() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("vaultkit-folder-swap-\(UUID())")
        vault = root.appendingPathComponent("vault")
        outside = root.appendingPathComponent("outside")
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        try fm.createDirectory(at: outside, withIntermediateDirectories: true)
    }

    deinit { try? fm.removeItem(at: root) }

    @Test func walkFolderSwappedAfterListing() throws {
        let nested = vault.appendingPathComponent("Nested")
        try fm.createDirectory(at: nested, withIntermediateDirectories: true)
        try "NESTED A".write(to: nested.appendingPathComponent("A.md"), atomically: true, encoding: .utf8)
        try "SAFE".write(to: vault.appendingPathComponent("Safe.md"), atomically: true, encoding: .utf8)
        try "OUTSIDE-SECRET".write(to: outside.appendingPathComponent("A.md"), atomically: true, encoding: .utf8)

        var swapped = false
        let notes = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: nil) { url in
            guard url.lastPathComponent == "A.md", url.deletingLastPathComponent().lastPathComponent == "Nested" else { return }
            swapped = true
            do {
                try fm.moveItem(at: nested, to: vault.appendingPathComponent(".held"))
                try fm.createSymbolicLink(at: nested, withDestinationURL: outside)
            } catch { Issue.record("Could not swap folder: \(error)") }
        }
        #expect(swapped)
        let bodies = Dictionary(uniqueKeysWithValues: notes.map { ($0.stableSourceKey, $0.flattenedBody) })
        #expect(bodies == ["Nested/A": "NESTED A", "Safe": "SAFE"])
        #expect(!notes.contains { $0.flattenedBody.contains("OUTSIDE-SECRET") })
    }

    @Test func walkFolderSwappedBeforeEntry() throws {
        for (folder, file, body) in [("A", "X.md", "A BODY"), ("B", "Y.md", "B BODY")] {
            let directory = vault.appendingPathComponent(folder)
            try fm.createDirectory(at: directory, withIntermediateDirectories: true)
            try body.write(to: directory.appendingPathComponent(file), atomically: true, encoding: .utf8)
            try "OUTSIDE-SECRET".write(to: outside.appendingPathComponent(file), atomically: true, encoding: .utf8)
        }

        var first: String?
        let notes = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: nil) { url in
            guard first == nil else { return }
            first = url.deletingLastPathComponent().lastPathComponent
            let other = first == "A" ? "B" : "A"
            let folder = vault.appendingPathComponent(other)
            do {
                try fm.moveItem(at: folder, to: vault.appendingPathComponent(".held-\(other)"))
                try fm.createSymbolicLink(at: folder, withDestinationURL: outside)
            } catch { Issue.record("Could not swap folder: \(error)") }
        }
        let firstFolder = try #require(first)
        #expect(firstFolder == "A" || firstFolder == "B")
        let bodies = Dictionary(uniqueKeysWithValues: notes.map { ($0.stableSourceKey, $0.flattenedBody) })
        if firstFolder == "A" {
            #expect(bodies == ["A/X": "A BODY"])
        } else {
            #expect(bodies == ["B/Y": "B BODY"])
        }
        #expect(!notes.contains { $0.flattenedBody.contains("OUTSIDE-SECRET") })
    }

    enum FolderSwap: CaseIterable, Sendable {
        case folderSwappedAfterOpen, folderReplacedAfterOpen
    }

    @Test(arguments: FolderSwap.allCases)
    func containedReadFolderSwappedAfterOpen(_ swap: FolderSwap) throws {
        let sub = vault.appendingPathComponent("Sub")
        try fm.createDirectory(at: sub, withIntermediateDirectories: true)
        try "inside".write(to: sub.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
        try "OUTSIDE-SECRET".write(to: outside.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
        var swapped = false
        let expected = swap == .folderSwappedAfterOpen
            ? "vault export path resolves outside the vault root after symlink expansion"
            : "vault export path changed while it was opened"
        #expect(throws: VaultKitError.adapterError(expected)) {
            try readContainedVaultFile("Sub/note.md", under: vault) { _ in
                swapped = true
                do {
                    try fm.moveItem(at: sub, to: vault.appendingPathComponent(".held"))
                    switch swap {
                    case .folderSwappedAfterOpen:
                        try fm.createSymbolicLink(at: sub, withDestinationURL: outside)
                    case .folderReplacedAfterOpen:
                        try fm.createDirectory(at: sub, withIntermediateDirectories: false)
                        try "REPLACED".write(to: sub.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
                    }
                } catch { Issue.record("Could not swap folder: \(error)") }
            }
        }
        #expect(swapped)
    }
}
