// HarnessMemoryTestsSupport.swift
//
// Shared sandbox helper and memory-file fixtures for the Harness Memory Mode
// tests, the Swift Testing suites for MootInstallerCore's Harness Memory Mode logic.
// Each suite lives in its own file beside this one.
//
// Coverage:
//   HarnessMemorySettings — settings.json merge/remove, idempotence, backup,
//                           round-trip (enable → disable → semantic equality)
//   HarnessMemoryCLAUDE   — sentinel block merge/remove, idempotence
//   HarnessMemoryHook     — script content, install/remove
//   HarnessMemoryMatcher  — path matching, slug/filename extraction
//   HarnessMemoryIngest   — mtime round-trip, move-after-confirm, failure-leaves-rest,
//                           opt-in respected, re-enable match by moot_memory_id or file
//                           fresh on changed content (never supersedes, never revives),
//                           restore-generated MEMORY.md discarded without filing
//   HarnessMemoryRestore  : collision refusal, rows left untouched, id in front matter,
//                           generated index bytes (pinned in both ports), round-trip with ingest
//   HarnessMemoryFrontMatter: the shared inject / strip vector (pinned in both ports),
//                           a second key beside moot_memory_id
//   LiveDaemonClient      : v2 envelope, paging, batch get, refusal frames, through
//                           QueuedResponseProtocol (no network)
//
// All tests use sandbox directories; no real ~/.claude or ~/.mootx01 paths are touched.
// The daemon is mocked via MockDaemonClient — tests do not require a live daemon.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - Sandbox helpers

func makeSandboxDir(tag: String = "harness-memory-test") throws -> URL {
    let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
        .appendingPathComponent("\(tag)-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
    return tmp
}

/// A Claude Code memory file as the harness writes it: a YAML block with
/// name, description and a `metadata:` mapping, then the body.
let kMemoryFileBody = "---\nname: bob-viewport\ndescription: \"wide\"\nmetadata:\n  node_type: memory\n  type: user\n  originSessionId: ca2fd6e7\n---\nbody\n"

/// The same file after an edit on disk (body changed, block intact).
let kMemoryFileBodyChanged = "---\nname: bob-viewport\ndescription: \"wide\"\nmetadata:\n  node_type: memory\n  type: user\n  originSessionId: ca2fd6e7\n---\nbody, revised\n"

func makeRecord(
    id: String, location: String, content: String, isSuperseded: Bool = false
) -> HarnessMemoryRecord {
    HarnessMemoryRecord(
        id: id, location: location, content: content,
        eventTime: Date(timeIntervalSinceReferenceDate: 0), isSuperseded: isSuperseded
    )
}

func offerDaemon() -> MockDaemonClient {
    let daemon = MockDaemonClient()
    daemon.listMemoriesResult = [
        makeRecord(id: "a", location: "harness-import/alpha/a.md", content: "A"),
        makeRecord(id: "b", location: "harness/alpha/b.md", content: "B"),
        makeRecord(id: "z", location: "harness-import/Zed/z.md", content: "Z"),
    ]
    return daemon
}

enum BackupBesideSetup: String, CaseIterable, Sendable {
    case absent, fresh, existingCopy, existingDirectoryCopy, directory, copyFails
}
