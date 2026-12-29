import Foundation
import Testing
import LocusKit
import GeniusLocusKit
import VaultKitTestSupport
@testable import VaultKit

/// Matches the key rule in rust/src/resident/vault_snapshot.rs (path components joined with `/`); no Rust test pins it.
@Suite struct DiskResidentVaultFilesTests {
    @Test func markdownModificationDatesKeysPerScalar() throws {
        let fm = FileManager.default
        let vault = fm.temporaryDirectory.appendingPathComponent("vaultkit-snapshot-\(UUID())", isDirectory: true)
        defer { try? fm.removeItem(at: vault) }

        for path in ["\u{301}b.md", "\u{301}dir/x.md", "dir/\u{301}x.md", "dir/x.md"] {
            let file = vault.appendingPathComponent(path)
            try fm.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data("x".utf8).write(to: file)
        }

        let snapshot = DiskResidentVaultFiles(vaultURL: vault).markdownModificationDates()
        #expect(Set(snapshot.keys) == ["\u{301}b.md", "\u{301}dir/x.md", "dir/\u{301}x.md", "dir/x.md"])
    }

    @Test func watcherReportsModificationOfScalarLeadingNote() async throws {
        let fm = FileManager.default
        let vault = fm.temporaryDirectory.appendingPathComponent("vaultkit-watcher-\(UUID())", isDirectory: true)
        defer { try? fm.removeItem(at: vault) }
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        let note = vault.appendingPathComponent("\u{301}b.md")
        try Data("x".utf8).write(to: note)

        let watcher = VaultWatcher(vaultURL: vault, pollIntervalSeconds: 600)
        let collector = SnapshotChangeCollector()
        try await watcher.start { changed, _ in await collector.append(changed) }
        try fm.setAttributes([.modificationDate: Date(timeIntervalSince1970: 1_750_000_000)], ofItemAtPath: note.path)
        await watcher.checkNow()
        await watcher.stop()
        let changed = await collector.allChanged()
        #expect(changed == ["\u{301}b.md"])
    }

    @Test func startupDrainRetainsScalarLeadingNote() async throws {
        let fm = FileManager.default
        let vault = fm.temporaryDirectory.appendingPathComponent("vaultkit-drain-\(UUID())", isDirectory: true)
        defer { try? fm.removeItem(at: vault) }
        for path in ["\u{301}b.md", "dir/x.md"] {
            let file = vault.appendingPathComponent(path)
            try fm.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data("x".utf8).write(to: file)
        }
        let baseline: [String: Date] = [
            "\u{301}b.md": try #require(fm.attributesOfItem(atPath: vault.appendingPathComponent("\u{301}b.md").path)[.modificationDate] as? Date),
            "dir/x.md": try #require(fm.attributesOfItem(atPath: vault.appendingPathComponent("dir/x.md").path)[.modificationDate] as? Date)
        ]
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "snapshot-drain")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600,
                                           now: { Date(timeIntervalSince1970: 1_700_000_000) })
        let snapshot = await service.drainStartupWindow(since: baseline)
        #expect(Set(snapshot.keys) == ["\u{301}b.md", "dir/x.md"])
        #expect(await service.blockedDeletions.isEmpty)
    }
}
