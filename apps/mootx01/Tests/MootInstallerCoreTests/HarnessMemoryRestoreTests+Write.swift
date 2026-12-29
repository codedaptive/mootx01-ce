// HarnessMemoryRestoreTests+Write.swift
//
// HarnessMemoryRestore writes: front-matter id, collision refusal, filters, failure.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryRestoreTests.swift.
// One behaviour's tests (HarnessMemoryRestore writes), kept together under the small-files test rule.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryRestoreTests {

    @Test("restore writes the file with moot_memory_id front matter and leaves the row untouched")
    func restoreWritesFile() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        daemon.listMemoriesResult = [
            makeRecord(id: "dr-1", location: "harness-import/my-project/notes.md", content: kMemoryFileBody)
        ]

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        let expectedPath = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("my-project/memory/notes.md").path
        #expect(FileManager.default.fileExists(atPath: expectedPath))
        let written = try String(contentsOfFile: expectedPath, encoding: .utf8)
        #expect(written == HarnessMemoryFrontMatter.inject(kMemoryFileBody, memoryId: "dr-1"))
        let stripped = HarnessMemoryFrontMatter.strip(written)
        #expect(stripped.memoryId == "dr-1")
        #expect(stripped.body == kMemoryFileBody)

        #expect(daemon.listedPrefixes == ["harness"], "one discovery query covers both location classes")
        #expect(restoredResults(results).count == 1)
    }

    @Test("restore refuses to overwrite an existing file (collision refusal)")
    func restoreRefusesOverwrite() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        // Pre-create the target file.
        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory")
        try FileManager.default.createDirectory(at: memoryDir, withIntermediateDirectories: true)
        let existingContent = "Existing content"
        try existingContent.write(
            to: memoryDir.appendingPathComponent("notes.md"),
            atomically: true, encoding: .utf8
        )

        let daemon = MockDaemonClient()
        daemon.listMemoriesResult = [
            makeRecord(id: "dr-2", location: "harness-import/proj/notes.md", content: kMemoryFileBody)
        ]

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        // File must not be overwritten.
        let path = memoryDir.appendingPathComponent("notes.md").path
        let onDisk = try String(contentsOfFile: path, encoding: .utf8)
        #expect(onDisk == existingContent, "existing file must not be overwritten")

        // Result must report a collision skip.
        let skipped = results.first {
            if case .skipped = $0.outcome { return true }; return false
        }
        #expect(skipped != nil)
    }

    @Test("restore: harness/* (born-in-estate) memories are also restored, with their id")
    func restoreHarnessBornMemories() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        // A memory born in the estate via the capture hook (location class harness/*).
        daemon.listMemoriesResult = [
            makeRecord(id: "dr-3", location: "harness/proj/captured.md", content: kMemoryFileBody)
        ]

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        let expectedPath = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory/captured.md").path
        let written = try String(contentsOfFile: expectedPath, encoding: .utf8)
        #expect(written == HarnessMemoryFrontMatter.inject(kMemoryFileBody, memoryId: "dr-3"))
        #expect(restoredResults(results).count == 1)
    }

    @Test("restore dedupes by id, skips superseded rows, rejects traversal, ignores other prefixes")
    func restoreFiltersDiscovery() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        daemon.listMemoriesResult = [
            makeRecord(id: "dup", location: "harness-import/proj/a.md", content: "A"),
            makeRecord(id: "dup", location: "harness-import/proj/a.md", content: "A"),
            makeRecord(id: "old", location: "harness-import/proj/b.md", content: "B", isSuperseded: true),
            makeRecord(id: "trav", location: "harness-import/../escape.md", content: "X"),
            makeRecord(id: "hidden", location: "harness/proj/.secret.md", content: "X"),
            makeRecord(id: "deep", location: "harness-import/proj/sub/c.md", content: "X"),
            makeRecord(id: "other", location: "harness-other/proj/d.md", content: "X"),
        ]

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory")
        let onDisk = Set((try? FileManager.default.contentsOfDirectory(atPath: memoryDir.path)) ?? [])
        #expect(onDisk == ["a.md", "MEMORY.md"], "one file plus the regenerated index; got \(onDisk)")
        #expect(restoredResults(results).count == 1)
        let skipped = results.filter { if case .skipped = $0.outcome { return true }; return false }
        #expect(skipped.map(\.location).sorted() == [
            "harness-import/../escape.md", "harness-import/proj/sub/c.md", "harness/proj/.secret.md",
        ], "rows under our prefixes with an unrestorable shape are reported")
        #expect(!results.contains { $0.location == "harness-other/proj/d.md" },
                "rows under another prefix are not ours to report")
        #expect(!FileManager.default.fileExists(
            atPath: HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home).appendingPathComponent("escape.md").path))
    }

    @Test("restore: a failed enumeration is one .failed result, a listing failure, and writes nothing")
    func restoreEnumerationFailure() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        daemon.listMemoriesError = DaemonError.refused(code: "estate_unavailable", message: "closed")
        daemon.listMemoriesResult = [
            makeRecord(id: "dr-x", location: "harness-import/proj/notes.md", content: kMemoryFileBody)
        ]

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        #expect(results.count == 1)
        #expect(results[0].outcome == .failed(#"Estate enumeration failed: refused(code: "estate_unavailable", message: "closed")"#))
        #expect(HarnessMemoryRestore.listingFailure(in: results) == #"refused(code: "estate_unavailable", message: "closed")"#)
        #expect(results[0].location == "harness")
        #expect(results[0].filePath == "")
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: projectsURL.path), "nothing written")
    }
}
