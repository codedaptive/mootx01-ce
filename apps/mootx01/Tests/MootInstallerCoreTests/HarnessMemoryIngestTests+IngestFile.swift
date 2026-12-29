// HarnessMemoryIngestTests+IngestFile.swift
//
// HarnessMemoryIngest.ingestFile: mtime as event_time, failure leaves the rest,
// kind=list for MEMORY.md.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryIngestTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryIngestTests {

    @Test("ingestFile uses file mtime as event_time (temporally correct)")
    func ingestFileMtimeRoundTrip() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        // Use a fixed historical date as the file's mtime.
        let mtime = Date(timeIntervalSinceReferenceDate: 800_000_000) // ~2026-05-10
        try makeProjectFixture(
            slug: "myproject",
            files: [("notes.md", "My note")],
            home: home,
            modificationDate: mtime
        )

        let fileURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("myproject/memory/notes.md")
        let daemon = MockDaemonClient()

        let result = await HarnessMemoryIngest.ingestFile(
            fileURL, projectSlug: "myproject", daemon: daemon, now: Date()
        )

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)")
            return
        }
        #expect(daemon.filedMemories.count == 1)
        let filed = daemon.filedMemories[0]
        #expect(filed.location == "harness-import/myproject/notes.md")
        #expect(filed.content == "My note")
        #expect(!filed.subject.isEmpty, "subject must be non-empty")
        // Event time must match the file mtime (within 1 second tolerance for
        // filesystem mtime precision).
        #expect(abs(filed.eventTime.timeIntervalSince(mtime)) < 1.0,
                "event_time must be the file mtime, not ingestion time")
    }

    @Test("ingestFile leaves other files intact when one fails mid-run")
    func ingestFileFailureLeavesRest() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        try makeProjectFixture(
            slug: "proj",
            files: [("ok.md", "good"), ("fail.md", "bad")],
            home: home
        )

        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        let okURL = projectsURL.appendingPathComponent("proj/memory/ok.md")
        let failURL = projectsURL.appendingPathComponent("proj/memory/fail.md")

        // ok.md succeeds; fail.md fails.
        let successDaemon = MockDaemonClient()
        let failDaemon = MockDaemonClient()
        failDaemon.fileMemoryError = URLError(.networkConnectionLost)

        let okResult = await HarnessMemoryIngest.ingestFile(
            okURL, projectSlug: "proj", daemon: successDaemon, now: Date()
        )
        let failResult = await HarnessMemoryIngest.ingestFile(
            failURL, projectSlug: "proj", daemon: failDaemon, now: Date()
        )

        guard case .filed = okResult.outcome else {
            Issue.record("Expected ok.md to be filed"); return
        }
        guard case .failed = failResult.outcome else {
            Issue.record("Expected fail.md to fail"); return
        }
        #expect(!FileManager.default.fileExists(atPath: okURL.path))
        #expect(FileManager.default.fileExists(atPath: failURL.path))
    }

    @Test("ingestFile uses kind=list for MEMORY.md files")
    func ingestFileMEMORYMDKind() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        try makeProjectFixture(slug: "proj", files: [("MEMORY.md", "# Index")], home: home)

        let fileURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory/MEMORY.md")
        let daemon = MockDaemonClient()
        _ = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon, now: Date())

        #expect(daemon.filedMemories.first?.kind == "list")
        #expect(!(daemon.filedMemories.first?.subject.isEmpty ?? true), "MEMORY.md ingest must carry a non-empty subject")
    }

    @Test("ingestFile: an authored MEMORY.md (no id, no generated marker) is filed with kind=list")
    func ingestFileAuthoredIndexFiles() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        // Authored by hand with its own front matter; neither carrier key present.
        let authored = "---\nname: index\nmetadata:\n  type: list\n---\n# Memory Index\n\n- [a.md](a.md)\n"
        try makeProjectFixture(slug: "proj", files: [("MEMORY.md", authored)], home: home)

        let fileURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory/MEMORY.md")
        let daemon = MockDaemonClient()
        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon, now: Date())

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.count == 1)
        #expect(daemon.filedMemories.first?.kind == "list")
        #expect(daemon.filedMemories.first?.content == authored, "authored bytes reach the estate unchanged")
        #expect(!FileManager.default.fileExists(atPath: fileURL.path))
    }

    @Test("ingestFile fails a subdirectory as unreadable")
    func ingestFileFailsSubdirectoryAsUnreadable() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let subURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory/sub", isDirectory: true)
        try FileManager.default.createDirectory(at: subURL, withIntermediateDirectories: true)
        let daemon = MockDaemonClient()

        let result = await HarnessMemoryIngest.ingestFile(subURL, projectSlug: "proj", daemon: daemon)

        guard case .failed(let reason) = result.outcome else {
            Issue.record("Expected .failed, got \(result.outcome)"); return
        }
        #expect(reason.hasPrefix("Could not read file"))
        var isDirectory: ObjCBool = false
        #expect(FileManager.default.fileExists(atPath: subURL.path, isDirectory: &isDirectory) && isDirectory.boolValue)
        #expect(daemon.filedMemories.isEmpty)
    }
}
