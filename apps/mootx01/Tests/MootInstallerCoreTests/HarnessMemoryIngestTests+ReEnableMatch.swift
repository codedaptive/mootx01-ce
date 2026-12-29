// HarnessMemoryIngestTests+ReEnableMatch.swift
//
// Re-enable: a restored file matched to its row by moot_memory_id; changed content
// files fresh at the row's location.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemoryIngestTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryIngestTests {

    @Test("re-enable: unchanged content matches its row, file removed, no estate write")
    func reEnableMatchedUnchanged() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "notes.md", body: kMemoryFileBody, memoryId: "id-1", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-1"] = makeRecord(
            id: "id-1", location: "harness-import/proj/notes.md", content: kMemoryFileBody
        )

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .matched = result.outcome else {
            Issue.record("Expected .matched, got \(result.outcome)"); return
        }
        #expect(daemon.gottenIds == ["id-1"])
        #expect(daemon.filedMemories.isEmpty, "a matched row is never re-filed")
        #expect(!FileManager.default.fileExists(atPath: fileURL.path), "matched file is removed")
    }

    @Test("summary line: two matched files print as matched, never as filed, with zero filings")
    func summaryLineMatchedIsNotFiled() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let daemon = MockDaemonClient()
        var results: [IngestResult] = []
        for (id, name) in [("id-a", "a.md"), ("id-b", "b.md")] {
            let fileURL = try makeRestoredFile(slug: "proj", name: name, body: kMemoryFileBody, memoryId: id, home: home)
            daemon.getMemoryResult[id] = makeRecord(id: id, location: "harness-import/proj/\(name)", content: kMemoryFileBody)
            results.append(await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon))
        }
        // The Rust port prints exactly this line for the same two inputs.
        #expect(HarnessMemoryIngest.summaryLine(results) == "filed 0, matched 2, discarded indexes 0, removed 2, skipped 0")
        #expect(daemon.filedMemories.isEmpty, "zero moot_file_memory calls back the printed word")
    }

    @Test("re-enable: changed content files fresh at the row's location; the old row is left untouched")
    func reEnableFilesFreshOnChange() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "notes.md", body: kMemoryFileBodyChanged, memoryId: "id-2", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-2"] = makeRecord(
            id: "id-2", location: "harness-import/proj/notes.md", content: kMemoryFileBody
        )

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .filed = result.outcome else {
            Issue.record("Expected .filed, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.count == 1, "exactly one moot_file_memory call, no mutation call of any kind")
        #expect(daemon.filedMemories.first?.location == "harness-import/proj/notes.md")
        #expect(daemon.filedMemories.first?.content == kMemoryFileBodyChanged,
                "the filed content is the stripped body, without moot_memory_id")
        #expect(!(daemon.filedMemories.first?.content.contains("moot_memory_id") ?? true))
        #expect(!FileManager.default.fileExists(atPath: fileURL.path))
    }

    @Test("re-enable: a failed filing on changed content leaves the file on disk and touches no row")
    func reEnableFilingFailsLeavesFile() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fileURL = try makeRestoredFile(
            slug: "proj", name: "notes.md", body: kMemoryFileBodyChanged, memoryId: "id-3", home: home
        )
        let daemon = MockDaemonClient()
        daemon.getMemoryResult["id-3"] = makeRecord(
            id: "id-3", location: "harness-import/proj/notes.md", content: kMemoryFileBody
        )
        daemon.fileMemoryError = URLError(.networkConnectionLost)

        let result = await HarnessMemoryIngest.ingestFile(fileURL, projectSlug: "proj", daemon: daemon)

        guard case .failed = result.outcome else {
            Issue.record("Expected .failed, got \(result.outcome)"); return
        }
        #expect(daemon.filedMemories.isEmpty, "the failed call never confirmed a write")
        #expect(FileManager.default.fileExists(atPath: fileURL.path), "file stays for the next sweep")
    }
}
