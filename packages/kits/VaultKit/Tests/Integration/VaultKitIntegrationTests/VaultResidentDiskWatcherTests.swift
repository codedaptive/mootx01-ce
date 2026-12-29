import Testing
import Foundation
@testable import VaultKit

// VaultWatcher on a real temp vault: polls report new, nested and deleted notes, nothing after stop, and the timer loop delivers.

// Thread-safe collector for async @Sendable closures in tests.
private actor ChangeCollector {
    var changed: [[String]] = []
    var deleted: [[String]] = []
    func appendChanged(_ c: [String]) { changed.append(c) }
    func appendDeleted(_ d: [String]) { deleted.append(d) }
    func allChanged() -> [String] { changed.flatMap { $0 } }
    func allDeleted() -> [String] { deleted.flatMap { $0 } }
}

extension VaultResidentDiskTests {

    // MARK: - VaultWatcher: poll detects new and deleted files
    //
    // Detection tests drive one poll cycle with `checkNow()` and a 600 s timer
    // that never fires during the test, so the verdict does not depend on the
    // wall clock.

    @Test("VaultWatcher detects a new .md file on the next poll")
    func watcherDetectsNewFile() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let watcher = VaultWatcher(vaultURL: vault, pollIntervalSeconds: 600)
        let collector = ChangeCollector()
        try await watcher.start { changed, _ in
            await collector.appendChanged(changed)
        }

        // Write a file after the start snapshot was taken.
        let note = vault.appendingPathComponent("TestNote.md")
        try "# Hello".write(to: note, atomically: true, encoding: .utf8)

        await watcher.checkNow()
        await watcher.stop()

        #expect(await collector.allChanged() == ["TestNote.md"])
    }

    /// A symlinked vault root must retain every nested directory in poll deltas.
    @Test("VaultWatcher reports nested vault-relative paths under a symlinked root")
    func watcherReportsNestedPathsUnderSymlinkedRoot() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let linkedRoot = vault.appendingPathExtension("link")
        try FileManager.default.createSymbolicLink(
            at: linkedRoot, withDestinationURL: vault.resolvingSymlinksInPath()
        )
        defer { try? FileManager.default.removeItem(at: linkedRoot) }
        let watcher = VaultWatcher(vaultURL: linkedRoot, pollIntervalSeconds: 600)
        let collector = ChangeCollector()
        try await watcher.start { changed, _ in
            await collector.appendChanged(changed)
        }
        let folder = vault.appendingPathComponent("a/b", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try "# Nested".write(to: folder.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
        await watcher.checkNow()
        await watcher.stop()
        let changed = await collector.allChanged()
        #expect(changed == ["a/b/note.md"])
    }

    @Test("VaultWatcher detects a deleted .md file on the next poll")
    func watcherDetectsDeletion() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // Write the file before the watcher starts so it is in the start snapshot.
        let note = vault.appendingPathComponent("Gone.md")
        try "# Gone".write(to: note, atomically: true, encoding: .utf8)

        let watcher = VaultWatcher(vaultURL: vault, pollIntervalSeconds: 600)
        let collector = ChangeCollector()
        try await watcher.start { _, deleted in
            await collector.appendDeleted(deleted)
        }

        try FileManager.default.removeItem(at: note)
        await watcher.checkNow()
        await watcher.stop()

        #expect(await collector.allDeleted() == ["Gone.md"])
    }

    @Test("VaultWatcher delivers nothing after stop")
    func watcherSilentAfterStop() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let watcher = VaultWatcher(vaultURL: vault, pollIntervalSeconds: 600)
        let collector = ChangeCollector()
        try await watcher.start { changed, _ in
            await collector.appendChanged(changed)
        }
        await watcher.stop()

        try "# Late".write(to: vault.appendingPathComponent("Late.md"), atomically: true, encoding: .utf8)
        await watcher.checkNow()

        #expect(await collector.allChanged().isEmpty)
    }

    // The timer loop itself: with no manual `checkNow()`, a 1 s timer must
    // deliver the change. The test waits for the delivery rather than for a
    // fixed interval, so it returns as soon as the poll lands; the time limit
    // bounds it if the loop never polls.
    @Test("VaultWatcher timer loop delivers a change without a manual poll",
          .timeLimit(.minutes(1)))
    func watcherTimerLoopDelivers() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let (deliveries, continuation) = AsyncStream<[String]>.makeStream()
        let watcher = VaultWatcher(vaultURL: vault, pollIntervalSeconds: 1)
        try await watcher.start { changed, _ in
            if !changed.isEmpty { continuation.yield(changed) }
        }

        try "# Tick".write(to: vault.appendingPathComponent("Tick.md"), atomically: true, encoding: .utf8)

        var iterator = deliveries.makeAsyncIterator()
        let first = await iterator.next()
        await watcher.stop()
        continuation.finish()

        #expect(first == ["Tick.md"])
    }
}
