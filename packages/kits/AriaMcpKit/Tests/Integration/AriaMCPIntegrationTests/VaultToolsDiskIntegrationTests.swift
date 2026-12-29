// VaultToolsDiskIntegrationTests.swift
//
// VaultTools checks that read a real vault directory on disk: the export
// stamp read refuses symlinks and traversal paths, the note hash skips a
// directory named `directory.md` and navigation files whose stem is `index` or
// `log` once every trailing `.md` is stripped, and the status snapshot refuses
// a `.moot` directory or manifest reached through a symlink. Each test builds
// directories and symlinks in its scratch directory, so the tests live in the
// integration group.

import Testing
import Foundation
import VaultKit
@testable import AriaMCP

@Suite("Vault tools (disk)", .serialized, .scratchDirectory)
struct VaultToolsDiskIntegrationTests {

    // MARK: - Harness

    private func makeTempVault() -> URL {
        ScratchDirectory.active
            .appendingPathComponent("vaulttools-\(UUID().uuidString)", isDirectory: true)
    }

    // MARK: - Export stamps

    /// The manifest stamp read must not follow a
    /// symlink (TOCTOU swap between the export's write and the hash read
    /// would stamp — and thereby disclose the hash of — any file this
    /// process can read), and must refuse a traversal path by construction
    /// rather than relying on fromIR having thrown first. A skipped symlink
    /// is simply not stamped, so the path surfaces as changed / needs review
    /// on the next reconcile.
    @Test func exportStampsSkipsSymlinksAndRefusesTraversal() throws {
        let fm = FileManager.default
        let vault = makeTempVault()
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: vault) }

        try "# Real note".write(
            to: vault.appendingPathComponent("Real.md"), atomically: true, encoding: .utf8)

        // A "note" swapped for a symlink pointing outside the vault — the
        // attacker's hash-oracle setup.
        let target = scratchURL("stamp-oracle", "md")
        try "outside-the-vault content".write(to: target, atomically: true, encoding: .utf8)
        defer { try? fm.removeItem(at: target) }
        try fm.createSymbolicLink(
            at: vault.appendingPathComponent("Swapped.md"), withDestinationURL: target)
        try fm.createSymbolicLink(at: vault.appendingPathComponent("Broken.md"),
                                  withDestinationURL: vault.appendingPathComponent("missing.md"))
        try fm.createDirectory(at: vault.appendingPathComponent("Directory.md"), withIntermediateDirectories: true)

        let stamps = try VaultTools.exportStamps(
            vaultURL: vault, writtenPaths: ["Real.md", "Real.md", "Swapped.md", "Broken.md", "Directory.md"])
        #expect(stamps.keys.sorted() == ["Real.md"],
                "the symlinked path must not be stamped; got \(stamps.keys.sorted())")

        // Traversal components are refused outright, independent of fromIR's
        // own guard.
        for path in ["../escape.md", "/absolute.md", "a\\b.md", "a//b.md", "a/./b.md", "a/../b.md", ""] {
            #expect(throws: VaultKitError.self) {
                _ = try VaultTools.exportStamps(vaultURL: vault, writtenPaths: [path])
            }
        }
    }

    // MARK: - Note hashes

    /// `hashAllNotes` must skip a sub-directory named `directory.md` rather
    /// than throwing. Caller-controlled vault contents may include such an
    /// entry; it is not a note and must not be treated as fatal.
    ///
    /// Security boundary: the `isRegularFile` guard in `hashAllNotes`'s
    /// enumeration loop skips any entry that is not a regular file, so the
    /// directory is never read.
    @Test func hashAllNotes_skips_directory_named_md() throws {
        let vault = makeTempVault()
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        // Create a sub-directory named "directory.md" — not a note.
        let dirMD = vault.appendingPathComponent("directory.md", isDirectory: true)
        try FileManager.default.createDirectory(at: dirMD, withIntermediateDirectories: true)

        // Also add a real note alongside the directory.
        try "# Real note\n\nContent.".write(
            to: vault.appendingPathComponent("real_note.md"), atomically: true, encoding: .utf8)

        // hashAllNotes must not throw; it must count only the regular .md file.
        let hashes: [String: String] = try VaultTools.hashAllNotes(vaultURL: vault)
        #expect(hashes.count == 1,
                "directory.md must be skipped; only real_note.md should be counted, got: \(hashes.keys.sorted())")
        #expect(hashes["real_note.md"] != nil,
                "real_note.md must appear in the hash map")
    }

    @Test func hashAllNotes_skips_okf_navigation_stem_all_md() throws {
        let vault = makeTempVault()
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        try FileManager.default.createDirectory(
            at: vault.appendingPathComponent("sub"), withIntermediateDirectories: true)
        for name in ["index.md.md", "log.md.md", "notes.md.md", "real_note.md", "sub/index.md.md"] {
            try "Note content".write(
                to: vault.appendingPathComponent(name), atomically: true, encoding: .utf8)
        }

        let hashes = try VaultTools.hashAllNotes(vaultURL: vault)
        #expect(hashes.keys.sorted() == ["notes.md.md", "real_note.md"])
    }

    // MARK: - Symlink containment

    @Test func statusSnapshotRefusesSiblingPrefixMootDir() throws {
        let fm = FileManager.default
        let parent = ScratchDirectory.active.appendingPathComponent("sibling-\(UUID().uuidString)")
        defer { try? fm.removeItem(at: parent) }
        let vault = parent.appendingPathComponent("vault", isDirectory: true)
        let foreign = parent.appendingPathComponent("vault-evil/.moot", isDirectory: true)
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        try fm.createDirectory(at: foreign, withIntermediateDirectories: true)
        try Data(#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#.utf8)
            .write(to: foreign.appendingPathComponent("export-manifest.json"))
        try fm.createSymbolicLink(at: vault.appendingPathComponent(".moot"), withDestinationURL: foreign)
        #expect(throws: VaultKitError.self) { try VaultTools.statusSnapshot(vaultURL: vault) }
    }

    @Test func statusSnapshotAcceptsContainedMootDir() throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        try VaultExportManifest.merge([:], stampedAt: Date(timeIntervalSince1970: 0), vaultURL: vault)
        let status = try VaultTools.statusSnapshot(vaultURL: vault)
        #expect(status.manifest?.exportedAt == "1970-01-01T00:00:00Z")
        #expect(status.manifest?.noteCount == 0)
    }

    /// A live manifest-path symlink is refused by the guard rather than followed.
    @Test func statusSnapshotRefusesSymlinkAtManifestPath() throws {
        let fm = FileManager.default
        let vault = makeTempVault()
        defer { try? fm.removeItem(at: vault) }
        let moot = vault.appendingPathComponent(".moot", isDirectory: true)
        try fm.createDirectory(at: moot, withIntermediateDirectories: true)
        let target = scratchURL("symlink-target", "json")
        let bytes = Data(#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#.utf8)
        try bytes.write(to: target)
        defer { try? fm.removeItem(at: target) }
        try fm.createSymbolicLink(at: moot.appendingPathComponent("export-manifest.json"), withDestinationURL: target)
        #expect(throws: VaultKitError.adapterError("The export manifest path is a symbolic link")) {
            try VaultTools.statusSnapshot(vaultURL: vault)
        }
        #expect(try Data(contentsOf: target) == bytes)
    }
}
