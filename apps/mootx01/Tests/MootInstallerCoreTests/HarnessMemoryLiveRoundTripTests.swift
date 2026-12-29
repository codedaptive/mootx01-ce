// HarnessMemoryLiveRoundTripTests.swift
//
// The env-gated live round trip (MOOT_HARNESS_LIVE_PORT) against a running daemon.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - Live round trip (env-gated)

/// Runs only with `MOOT_HARNESS_LIVE_PORT=<port>` set: restore the daemon's
/// harness memories into a temp home, ingest every restored file back, and
/// prove the estate's id set is unchanged. Nothing under the real home is touched.
@Suite("HarnessMemory live round trip")
struct HarnessMemoryLiveRoundTripTests {

    // This round trip needs a running daemon, so only an explicit live port opts in.
    @Test("restore then ingest against the live daemon leaves every id in place",
          .enabled(if: ProcessInfo.processInfo.environment["MOOT_HARNESS_LIVE_PORT"] != nil,
                   "opt-in live check: needs a running daemon; set MOOT_HARNESS_LIVE_PORT=<port>"))
    func liveRoundTrip() async throws {
        let port = try #require(Int(ProcessInfo.processInfo.environment["MOOT_HARNESS_LIVE_PORT"] ?? ""))
        let client = LiveDaemonClient(port: port)
        let dir = try makeSandboxDir(tag: "live-round-trip")
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")

        let before = try await client.listMemories(locationPrefix: "harness")
        let beforeIds = Set(before.map(\.id))
        var byId: [String: HarnessMemoryRecord] = [:]
        for record in before { byId[record.id] = record }

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: client, accept: { _, _ in true })
        let restored = results.filter { if case .restored = $0.outcome { return true }; return false }
        if before.count > 200 {
            #expect(restored.count > 200, "paging: more than one server page restored")
        }

        for result in restored {
            let url = URL(fileURLWithPath: result.filePath)
            let raw = try String(contentsOf: url, encoding: .utf8)
            let stripped = HarnessMemoryFrontMatter.strip(raw)
            let id = try #require(stripped.memoryId, "restored file carries its id: \(result.filePath)")
            let record = try #require(byId[id], "restored id was listed before restore")
            #expect(stripped.body == record.content, "body matches the row: \(result.location)")
            #expect(record.location == result.location)
        }

        // Re-enable ingests every file in every restored directory, the generated
        // MEMORY.md indexes included: those are discarded, every other file matches.
        var matched = 0
        var discardedIndexes = 0
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        let slugs = try FileManager.default.contentsOfDirectory(atPath: projectsURL.path).sorted()
        for slug in slugs {
            let memoryDir = projectsURL.appendingPathComponent(slug).appendingPathComponent("memory")
            for name in try FileManager.default.contentsOfDirectory(atPath: memoryDir.path).sorted() {
                let url = memoryDir.appendingPathComponent(name)
                let ingest = await HarnessMemoryIngest.ingestFile(url, projectSlug: slug, daemon: client)
                switch ingest.outcome {
                case .matched: matched += 1
                case .discardedIndex: discardedIndexes += 1
                case .filed: Issue.record("re-enable filed a fresh row for \(slug)/\(name)")
                default: Issue.record("expected .matched or .discardedIndex for \(slug)/\(name), got \(ingest.outcome)")
                }
            }
        }

        let after = try await client.listMemories(locationPrefix: "harness")
        let afterIds = Set(after.map(\.id))
        #expect(beforeIds == afterIds, "the estate's id set is unchanged")
        let locations = after.map(\.location)
        #expect(Set(locations).count == locations.count, "no duplicate locations after re-enable")
        #expect(matched == restored.count)
        print("LIVE ROUND TRIP \(port): before=\(before.count) after=\(after.count) restored=\(restored.count) matched=\(matched) discarded_indexes=\(discardedIndexes) ids=\(afterIds.sorted().joined(separator: ","))")
    }
}
