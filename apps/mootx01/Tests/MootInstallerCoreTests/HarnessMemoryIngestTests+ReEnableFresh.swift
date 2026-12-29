// HarnessMemoryIngestTests+ReEnableFresh.swift
//
// Re-enable: unknown ids, missing ids, rows elsewhere and hook-captured rows; a
// failed lookup files nothing.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryIngestTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryIngestTests {

    @Test("re-enable: unknown id files the stripped body fresh")
    func reEnableUnknownIdFilesFresh() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "notes.md", body: kMemoryFileBody, memoryId: "id-4", home: home
        )
        let daemon = MockDaemonClient()   // no row for id-4: getMemory answers nil

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)"); return
        }
        #expect(daemon.gottenIds == ["id-4"])
        #expect(daemon.filedMemories.count == 1)
        #expect(daemon.filedMemories.first?.location == "harness-import/proj/notes.md")
        #expect(daemon.filedMemories.first?.content == kMemoryFileBody)
        #expect(!FileManager.default.fileExists(atPath: fileURL.path))
    }

    @Test("ingest: a file without moot_memory_id files unchanged and never asks the estate")
    func noFrontMatterIdFilesFresh() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        try makeProjectFixture(slug: "proj", files: [("notes.md", kMemoryFileBody)], home: home)
        let fileURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("proj/memory/notes.md")
        let daemon = MockDaemonClient()

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)"); return
        }
        #expect(daemon.gottenIds.isEmpty, "no id, no lookup")
        #expect(daemon.filedMemories.count == 1)
        #expect(daemon.filedMemories.first?.content == kMemoryFileBody, "content filed byte-identical")
    }

    @Test("re-enable: a row matches only at the file's own location; a row elsewhere files the body fresh", arguments: [
        ("notes.md", "harness-import/other-project/notes.md", false),
        ("notes.md", #"harness-import/proj/sub\notes.md"#, false),
        ("notes.md", "harness-import/proj/C:notes.md", false),
        ("notes.md", "proj/notes.md", false),
        (#"sub\notes.md"#, #"harness-import/proj/sub\notes.md"#, true),
        ("C:notes.md", "harness-import/proj/C:notes.md", true),
    ])
    func reEnableRowLocationMatch(name: String, rowLocation: String, matches: Bool) async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: name, body: kMemoryFileBody, memoryId: "id-6", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-6"] = makeRecord(id: "id-6", location: rowLocation, content: kMemoryFileBody)

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        switch (result.outcome, matches) {
        case (.matched, true):
            #expect(daemon.filedMemories.isEmpty)
        case (.filed, false):
            #expect(daemon.filedMemories.count == 1)
            #expect(daemon.filedMemories.first?.location == "harness-import/proj/notes.md")
        default:
            Issue.record("Expected \(matches ? ".matched" : ".filed"), got \(result.outcome)")
        }
        #expect(!FileManager.default.fileExists(atPath: fileURL.path))
    }

    @Test("re-enable: a hook-captured row (harness/<slug>/<name>) matches too")
    func reEnableCapturedRowMatches() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "captured.md", body: kMemoryFileBody, memoryId: "id-7", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-7"] = makeRecord(
            id: "id-7", location: "harness/proj/captured.md", content: kMemoryFileBody
        )

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .matched = result.outcome else {
            Issue.record("Expected .matched, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.isEmpty)
    }

    @Test("re-enable: a changed hook-captured row files fresh at the row's own harness/ location")
    func reEnableCapturedRowChangedFilesInPlace() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "note.md", body: kMemoryFileBodyChanged, memoryId: "id-9", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-9"] = makeRecord(
            id: "id-9", location: "harness/proj/note.md", content: kMemoryFileBody
        )

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.count == 1, "exactly one moot_file_memory call, no mutation call of any kind")
        #expect(daemon.filedMemories[0].location == "harness/proj/note.md", "a harness/ row stays a harness/ row")
        #expect(daemon.filedMemories[0].content == kMemoryFileBodyChanged)
        #expect(!FileManager.default.fileExists(atPath: fileURL.path))
    }

    @Test("re-enable: a failed lookup leaves the file and files nothing (no duplicate risk)")
    func reEnableLookupFailureLeavesFile() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "notes.md", body: kMemoryFileBody, memoryId: "id-8", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryError = URLError(.networkConnectionLost)

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .failed = result.outcome else {
            Issue.record("Expected .failed, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.isEmpty)
        #expect(FileManager.default.fileExists(atPath: fileURL.path))
    }
}
