// LiveDaemonClientV2ParserTests+CursorErrors.swift
//
// LiveDaemonClient cursor errors: other refusals, missing, repeated and alternating
// cursors, and restore on a tail it cannot reach.
// Part of the Harness Memory Mode tests; the suite is declared in LiveDaemonClientV2ParserTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension LiveDaemonClientV2ParserTests {

    @Test("listMemories: a refusal other than a cursor code propagates; a page without has_more is a parse error")
    func listMemoriesRefusalAndMalformedPage() async throws {
        let client = makeQueuedClient()
        QueuedResponseProtocol.enqueue([(200, makeRefusalFrame(
            tool: "moot_memory_list", code: "estate_unavailable", message: "closed", retryable: true))])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.refused(estate_unavailable)")
        } catch DaemonError.refused(let code, _) {
            #expect(code == "estate_unavailable")
        }

        let noHasMore = """
        {"jsonrpc":"2.0","id":1,"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[],"revision":"abc"}},"content":[]}}
        """.data(using: .utf8)!
        QueuedResponseProtocol.enqueue([(200, noHasMore)])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.parseError")
        } catch DaemonError.parseError {
            // A page that does not say whether more follow is not an empty wing.
        }
    }

    @Test("listMemories: has_more true without next_cursor is an error, not a truncated wing")
    func listMemoriesHasMoreWithoutCursorThrows() async throws {
        let client = makeQueuedClient()
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let rows = Array((try fixtureDataObject(page1)["memories"] as? [[String: Any]] ?? []).prefix(3))
        QueuedResponseProtocol.enqueue([(200, try makeListFrame(rows: rows, hasMore: true, nextCursor: nil))])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.parseError; the rest of the wing is unreachable")
        } catch DaemonError.parseError {
        }
    }

    @Test("listMemories: a repeated next_cursor is an error, not a truncated wing")
    func listMemoriesRepeatedCursorThrows() async throws {
        let client = makeQueuedClient()
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let rows = Array((try fixtureDataObject(page1)["memories"] as? [[String: Any]] ?? []).prefix(3))
        QueuedResponseProtocol.enqueue([
            (200, try makeListFrame(rows: Array(rows.prefix(2)), hasMore: true, nextCursor: "c1")),
            (200, try makeListFrame(rows: Array(rows.suffix(1)), hasMore: true, nextCursor: "c1")),
        ])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.parseError on a cursor already used")
        } catch DaemonError.parseError {
            // Two pages were read; neither is returned as the whole wing.
        }
        #expect(QueuedResponseProtocol.requests(for: "moot_memory_list").count == 2)
    }

    @Test("listMemories: an alternating cursor (c1, c2, c1) throws rather than spinning")
    func listMemoriesAlternatingCursorThrowsRatherThanSpinning() async throws {
        // The third page repeats the FIRST cursor, not the one immediately
        // before it. A single-value "last cursor" comparison walks straight
        // past this and loops forever; only tracking every cursor seen (a
        // Set) catches it. Distinct rows on each page so the pages cannot be
        // mistaken for one another.
        let client = makeQueuedClient()
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let rows = Array((try fixtureDataObject(page1)["memories"] as? [[String: Any]] ?? []).prefix(3))
        QueuedResponseProtocol.enqueue([
            (200, try makeListFrame(rows: [rows[0]], hasMore: true, nextCursor: "c1")),
            (200, try makeListFrame(rows: [rows[1]], hasMore: true, nextCursor: "c2")),
            (200, try makeListFrame(rows: [rows[2]], hasMore: true, nextCursor: "c1")),
        ])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.parseError on a cursor already used")
        } catch DaemonError.parseError {
            // Three pages were read; the client must not spin past the repeat.
        }
        let lists = QueuedResponseProtocol.requests(for: "moot_memory_list")
        #expect(lists.count == 3, "the loop must stop at the third page, not spin forever")
        #expect(QueuedResponseProtocol.arguments(of: lists[1])["cursor"] as? String == "c1", "second request carries page1's cursor")
        #expect(QueuedResponseProtocol.arguments(of: lists[2])["cursor"] as? String == "c2", "third request carries page2's cursor")
    }

    @Test("restore through LiveDaemonClient: has_more without a cursor is one listing failure and zero files")
    func restoreThroughClientUnreachableTailWritesNothing() async throws {
        let dir = try makeSandboxDir(tag: "restore-live-tail")
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let rows = Array((try fixtureDataObject(page1)["memories"] as? [[String: Any]] ?? []).prefix(3))
        QueuedResponseProtocol.enqueue([(200, try makeListFrame(rows: rows, hasMore: true, nextCursor: nil))])
        let client = makeQueuedClient()

        let results = await HarnessMemoryRestore.restore(homeDirectory: home, daemon: client, accept: { _, _ in true })

        #expect(results.count == 1)
        #expect(results[0].outcome == .failed("Estate enumeration failed: parseError"))
        #expect(HarnessMemoryRestore.listingFailure(in: results) == "parseError")
        let projectsURL = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: projectsURL.path), "zero files written")
    }
}
