// HarnessMemoryRestoreTests+IndexRoundTrip.swift
//
// One behaviour's tests (the generated MEMORY.md index and the restore / ingest
// round trip), kept together under the small-files test rule.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryRestoreTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

/// A MEMORY.md index has no front matter block.
private let kMemoryIndexBody = "# Memory Index\n"

/// The front matter block restore puts on the MEMORY.md it generates.
private let kGeneratedIndexPrefix = "---\nmetadata:\n  moot_generated_index: true\n---\n"

extension HarnessMemoryRestoreTests {

    @Test("restore regenerates one MEMORY.md per slug listing only that slug's files")
    func restoreMemoryIndexPerSlug() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        daemon.listMemoriesResult = [
            makeRecord(id: "a1", location: "harness-import/alpha/one.md", content: "1"),
            makeRecord(id: "b1", location: "harness-import/beta/two.md", content: "2"),
            makeRecord(id: "b2", location: "harness/beta/three.md", content: "3"),
        ]

        _ = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        let alphaIndex = try String(
            contentsOf: projectsURL.appendingPathComponent("alpha/memory/MEMORY.md"), encoding: .utf8)
        let betaIndex = try String(
            contentsOf: projectsURL.appendingPathComponent("beta/memory/MEMORY.md"), encoding: .utf8)
        #expect(alphaIndex == kGeneratedIndexPrefix + "# Memory Index\n\n- [one.md](one.md)\n")
        // Names are sorted in byte order, not in the order the estate listed the rows.
        #expect(betaIndex == kGeneratedIndexPrefix + "# Memory Index\n\n- [three.md](three.md)\n- [two.md](two.md)\n")
    }

    @Test("restore: generated MEMORY.md bytes are pinned (shared vector, both ports)")
    func restoreGeneratedIndexBytes() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let daemon = MockDaemonClient()
        daemon.listMemoriesResult = [
            makeRecord(id: "id-b", location: "harness-import/slug/b.md", content: "B"),
            makeRecord(id: "id-a", location: "harness-import/slug/a.md", content: "A"),
        ]
        _ = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: daemon, accept: { _, _ in true })

        let indexURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("slug/memory/MEMORY.md")
        let index = try String(contentsOf: indexURL, encoding: .utf8)
        #expect(index == "---\nmetadata:\n  moot_generated_index: true\n---\n# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n")
        let marker = HarnessMemoryFrontMatter.strip(index, key: HarnessMemoryFrontMatter.generatedIndexKey)
        #expect(marker.value == "true")
        #expect(HarnessMemoryFrontMatter.strip(index).memoryId == nil, "a generated index carries no memory id")
    }

    @Test("restore then re-ingest: the generated MEMORY.md is discarded, both files match, nothing filed")
    func restoreThenReIngestDiscardsGeneratedIndex() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let rows = [
            makeRecord(id: "id-a", location: "harness-import/slug/a.md", content: "A"),
            makeRecord(id: "id-b", location: "harness-import/slug/b.md", content: "B"),
        ]
        let restoreDaemon = MockDaemonClient()
        restoreDaemon.listMemoriesResult = rows
        _ = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: restoreDaemon, accept: { _, _ in true })

        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("slug/memory")
        let names = try FileManager.default.contentsOfDirectory(atPath: memoryDir.path).sorted()
        #expect(names == ["MEMORY.md", "a.md", "b.md"])
        let index = try String(contentsOf: memoryDir.appendingPathComponent("MEMORY.md"), encoding: .utf8)
        #expect(index == "---\nmetadata:\n  moot_generated_index: true\n---\n# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n")

        let reEnableDaemon = MockDaemonClient()
        for row in rows { reEnableDaemon.getMemoryResult[row.id] = row }
        var outcomes: [String] = []
        for name in ["a.md", "b.md", "MEMORY.md"] {
            let result = await HarnessMemoryIngest.ingestFile(
                memoryDir.appendingPathComponent(name), projectSlug: "slug", daemon: reEnableDaemon)
            switch result.outcome {
            case .matched: outcomes.append("matched")
            case .discardedIndex: outcomes.append("discardedIndex")
            default: outcomes.append("\(result.outcome)")
            }
        }
        #expect(outcomes == ["matched", "matched", "discardedIndex"])
        #expect(reEnableDaemon.filedMemories.isEmpty, "a disable → enable cycle adds no estate row")
        #expect(reEnableDaemon.gottenIds.sorted() == ["id-a", "id-b"], "the index makes no estate call")
        let remaining = (try? FileManager.default.contentsOfDirectory(atPath: memoryDir.path)) ?? ["unreadable"]
        #expect(remaining.isEmpty, "directory empty after re-ingest; got \(remaining)")
    }

    @Test("full round-trip: ingest → restore → ingest leaves every id in place, nothing re-filed")
    func fullRoundTrip() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let slug = "round-trip-project"
        let mtime = Date(timeIntervalSinceReferenceDate: 700_000_000)

        // Set up fixture: a memory file plus the MEMORY.md index.
        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("\(slug)/memory")
        try FileManager.default.createDirectory(at: memoryDir, withIntermediateDirectories: true)
        let noteURL = memoryDir.appendingPathComponent("important.md")
        let indexURL = memoryDir.appendingPathComponent("MEMORY.md")
        try kMemoryFileBody.write(to: noteURL, atomically: true, encoding: .utf8)
        try kMemoryIndexBody.write(to: indexURL, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.modificationDate: mtime], ofItemAtPath: noteURL.path)

        // Ingest phase — use a mock that records what was filed.
        let ingestDaemon = MockDaemonClient()
        for url in [noteURL, indexURL] {
            let ingestResult = await HarnessMemoryIngest.ingestFile(url, projectSlug: slug, daemon: ingestDaemon)
            guard case .filed = ingestResult.outcome else {
                Issue.record("Ingest failed: \(ingestResult.outcome)"); return
            }
            #expect(!FileManager.default.fileExists(atPath: url.path))
        }
        #expect(ingestDaemon.filedMemories.count == 2)
        let filedNote = ingestDaemon.filedMemories[0]
        #expect(abs(filedNote.eventTime.timeIntervalSince(mtime)) < 1.0, "event_time must equal file mtime")
        #expect(!filedNote.subject.isEmpty, "ingest round-trip must carry a non-empty subject")
        #expect(ingestDaemon.filedMemories[1].kind == "list")

        // Restore phase: the mock returns the filed records with their estate ids.
        let restoreDaemon = MockDaemonClient()
        let rows = ingestDaemon.filedMemories.enumerated().map { index, filed in
            makeRecord(id: "row-\(index)", location: filed.location, content: filed.content)
        }
        restoreDaemon.listMemoriesResult = rows
        let restoreResults = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: restoreDaemon, accept: { _, _ in true })
        #expect(restoredResults(restoreResults).count == 2)

        // Files are back at their paths with the id in front matter and the body intact.
        let restoredNote = try String(contentsOf: noteURL, encoding: .utf8)
        #expect(restoredNote == HarnessMemoryFrontMatter.inject(kMemoryFileBody, memoryId: "row-0"))
        let restoredIndex = try String(contentsOf: indexURL, encoding: .utf8)
        #expect(restoredIndex == HarnessMemoryFrontMatter.inject(kMemoryIndexBody, memoryId: "row-1"))

        // Re-enable: every file matches its row; nothing is filed or mutated.
        let reEnableDaemon = MockDaemonClient()
        for row in rows { reEnableDaemon.getMemoryResult[row.id] = row }
        for url in [noteURL, indexURL] {
            let again = await HarnessMemoryIngest.ingestFile(url, projectSlug: slug, daemon: reEnableDaemon)
            guard case .matched = again.outcome else {
                Issue.record("Expected .matched for \(url.lastPathComponent), got \(again.outcome)"); return
            }
            #expect(!FileManager.default.fileExists(atPath: url.path))
        }
        #expect(reEnableDaemon.gottenIds.sorted() == ["row-0", "row-1"])
        #expect(reEnableDaemon.filedMemories.isEmpty, "ids unchanged: nothing re-filed")
    }
}
