// LiveDaemonClientV2ParserTests+Refusals.swift
//
// LiveDaemonClient refusal frames: memory_not_found, JSON-RPC errors, cursor_stale restart.
// Part of the Harness Memory Mode tests; the suite is declared in LiveDaemonClientV2ParserTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension LiveDaemonClientV2ParserTests {

    // MARK: Refusal frames

    @Test("getMemory: memory_not_found refusal answers nil; any other refusal throws")
    func getMemoryRefusals() async throws {
        QueuedResponseProtocol.enqueue([(200, kMemoryNotFoundFrame)])
        let client = makeQueuedClient()
        let missing = try await client.getMemory(id: "no-such-id")
        #expect(missing == nil)

        QueuedResponseProtocol.enqueue([(200, makeRefusalFrame(
            tool: "moot_memory_get", code: "estate_unavailable", message: "estate closed", retryable: true))])
        do {
            _ = try await client.getMemory(id: "any-id")
            Issue.record("expected DaemonError.refused(estate_unavailable)")
        } catch DaemonError.refused(let code, let message) {
            #expect(code == "estate_unavailable")
            #expect(message == "estate closed")
        }
    }

    @Test("getMemory: a top-level JSON-RPC error is a refusal with code rpc_error, not an unknown id")
    func getMemoryRpcErrorThrows() async throws {
        let body = """
        {"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"memory not found"}}
        """.data(using: .utf8)!
        QueuedResponseProtocol.enqueue([(200, body)])
        let client = makeQueuedClient()
        do {
            _ = try await client.getMemory(id: "x")
            Issue.record("expected DaemonError.refused(rpc_error)")
        } catch DaemonError.refused(let code, let message) {
            #expect(code == "rpc_error")
            #expect(message == "memory not found")
        }
    }

    @Test("listMemories restarts without a cursor on cursor_stale, at most three times")
    func listMemoriesRestartsOnStaleCursor() async throws {
        let fx = try pageFixtures()
        QueuedResponseProtocol.enqueue(
            [(200, fx.page1), (200, kCursorStaleFrame), (200, fx.page1), (200, fx.page2)]
            + (try makeGetFrames(rows: fx.rows)))
        let client = makeQueuedClient()

        let records = try await client.listMemories(locationPrefix: "harness-import/")

        #expect(records.count == 207)
        let lists = QueuedResponseProtocol.requests(for: "moot_memory_list").map { QueuedResponseProtocol.arguments(of: $0) }
        #expect(lists.count == 4)
        #expect(lists[0]["cursor"] == nil)
        #expect(lists[1]["cursor"] as? String == fx.cursor)
        #expect(lists[2]["cursor"] == nil, "restart after cursor_stale carries no cursor")
        #expect(lists[3]["cursor"] as? String == fx.cursor)

        // Four stale answers exhaust the three restarts: the refusal propagates.
        QueuedResponseProtocol.enqueue([
            (200, fx.page1), (200, kCursorStaleFrame),
            (200, fx.page1), (200, kCursorStaleFrame),
            (200, fx.page1), (200, kCursorStaleFrame),
            (200, fx.page1), (200, kCursorStaleFrame),
        ])
        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.refused(cursor_stale)")
        } catch DaemonError.refused(let code, _) {
            #expect(code == "cursor_stale")
        }
        #expect(QueuedResponseProtocol.requests(for: "moot_memory_list").count == 8)
    }
}
