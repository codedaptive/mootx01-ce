// LiveDaemonClientV2ParserTests+RestoreThroughClient.swift
//
// HarnessMemoryRestore through LiveDaemonClient: files on disk are the assertion.
// Part of the Harness Memory Mode tests; the suite is declared in LiveDaemonClientV2ParserTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension LiveDaemonClientV2ParserTests {

    // MARK: Restore through the live client (files on disk are the assertion)

    @Test("restore through LiveDaemonClient: cursor_stale restart, every record lands on disk")
    func restoreThroughClientRestartsAndWritesAll() async throws {
        let dir = try makeSandboxDir(tag: "restore-live-client")
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let fx = try pageFixtures()
        QueuedResponseProtocol.enqueue(
            [(200, fx.page1), (200, kCursorStaleFrame), (200, fx.page1), (200, fx.page2)]
            + (try makeGetFrames(rows: fx.rows)))
        let client = makeQueuedClient()

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: client, accept: { _, _ in true })

        let restored = results.filter { if case .restored = $0.outcome { return true }; return false }
        #expect(restored.count == fx.rows.count)
        let memoryDir = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
            .appendingPathComponent("bigslug/memory")
        let names = try FileManager.default.contentsOfDirectory(atPath: memoryDir.path)
        // Every record's file, plus the MEMORY.md index restore regenerates for the slug.
        var idsOnDisk = Set<String>()
        for name in names where name != "MEMORY.md" {
            let raw = try String(contentsOf: memoryDir.appendingPathComponent(name), encoding: .utf8)
            if let id = HarnessMemoryFrontMatter.strip(raw).memoryId { idsOnDisk.insert(id) }
        }
        #expect(idsOnDisk.count == fx.rows.count)
        #expect(idsOnDisk == Set(fx.rows.map(\.id)))
        #expect(names.contains("MEMORY.md"))
        #expect(names.count == fx.rows.count + 1)

        let lists = QueuedResponseProtocol.requests(for: "moot_memory_list").map { QueuedResponseProtocol.arguments(of: $0) }
        #expect(lists.count == 4)
        #expect(lists[2]["cursor"] == nil, "the third list request restarts without a cursor")
        #expect(QueuedResponseProtocol.requests(for: "moot_update_memory").isEmpty, "restore mutates nothing")
    }

    @Test("restore through LiveDaemonClient: a get refusal is one listing failure and zero files")
    func restoreThroughClientRefusalWritesNothing() async throws {
        let dir = try makeSandboxDir(tag: "restore-live-refusal")
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        // page1 fixture cut to three rows with has_more false.
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let rows = Array((try fixtureDataObject(page1)["memories"] as? [[String: Any]] ?? []).prefix(3))
        #expect(rows.count == 3)
        QueuedResponseProtocol.enqueue([
            (200, try makeListFrame(rows: rows, hasMore: false, nextCursor: nil)),
            (200, kMemoryNotFoundFrame),
        ])
        let client = makeQueuedClient()

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: client, accept: { _, _ in true })

        #expect(results.count == 1)
        #expect(results[0].outcome == .failed(#"Estate enumeration failed: refused(code: "memory_not_found", message: "memory not found")"#))
        #expect(HarnessMemoryRestore.listingFailure(in: results) == #"refused(code: "memory_not_found", message: "memory not found")"#)
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: projectsURL.path), "zero files written")
    }
}
