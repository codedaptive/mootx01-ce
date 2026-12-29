// LiveDaemonClientV2ParserTests+Envelope.swift
//
// LiveDaemonClient v2 envelope: HTTP status, list/get envelope, prefix handling,
// superseded state.
// Part of the Harness Memory Mode tests; the suite is declared in LiveDaemonClientV2ParserTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// v2 JSON-RPC response bodies used by the parser tests below.
// These shapes match the fixtures captured from the v2 binaries at
// distribution/plugin/tests/fixtures/swift_memory_list.json and swift_memory_get.json.
private let kV2ListResponse = """
{"jsonrpc":"2.0","id":1,"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"has_more":false,"memories":[{"memory_id":"test-id-1","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"test-id-1"}},"subject":"MEMORY.md index","provenance":"imported"}],"revision":"abc"}},"content":[{"type":"text","text":"Enumerated 1 memory."}]}}
""".data(using: .utf8)!

private let kV2GetResponse = """
{"jsonrpc":"2.0","id":1,"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_get","data":{"memories":[{"memory_id":"test-id-1","placement":{"wing":"Agentic Memory","room":"harness-import/testslug/MEMORY.md"},"content":"# Memory Index for testslug","event_time":"2026-09-09T00:00:00Z","state":"active","subject":"MEMORY.md index"}]}},"content":[{"type":"text","text":"Retrieved memory."}]}}
""".data(using: .utf8)!

private let kV2GetResponseSuperseded = """
{"jsonrpc":"2.0","id":1,"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_get","data":{"memories":[{"memory_id":"test-id-sup","placement":{"wing":"Agentic Memory","room":"harness-import/testslug/notes.md"},"content":"# Old notes","event_time":"2026-09-09T00:00:00Z","state":"superseded","subject":"notes"}]}},"content":[{"type":"text","text":"Retrieved memory."}]}}
""".data(using: .utf8)!

extension LiveDaemonClientV2ParserTests {

    @Test("non-200 HTTP responses preserve their status in DaemonError.httpError")
    func non200ResponseThrowsHttpError() async throws {
        for status in [201, 401, 503] {
            // Invalid JSON makes the status-before-body-parse order observable.
            QueuedResponseProtocol.enqueue([(status, Data("not JSON".utf8))])
            let client = makeQueuedClient()
            do {
                _ = try await client.listMemories(locationPrefix: "harness-import/testslug/MEMORY.md")
                Issue.record("HTTP \(status) must throw DaemonError.httpError")
            } catch DaemonError.httpError(let received) {
                #expect(received == status)
            }
            #expect(QueuedResponseProtocol.requests(for: "moot_memory_list").count == 1)
        }
    }

    @Test("listMemories reads v2 envelope: result.structuredContent.data.memories")
    func listMemoriesReadsV2Envelope() async throws {
        // Feed list response + get follow-up through the actual LiveDaemonClient parser.
        // Proves the parser reads result.structuredContent.data.memories (not result.memories).
        QueuedResponseProtocol.enqueue([
            (200, kV2ListResponse),
            (200, kV2GetResponse),
        ])
        let client = makeQueuedClient()
        let records = try await client.listMemories(locationPrefix: "harness-import/testslug/MEMORY.md")
        #expect(records.count == 1, "must return 1 record after get follow-up")
        #expect(records[0].id == "test-id-1")
        #expect(records[0].location == "harness-import/testslug/MEMORY.md", "location from placement.room")
        #expect(records[0].content == "# Memory Index for testslug")
        #expect(!records[0].isSuperseded)
        let lists = QueuedResponseProtocol.requests(for: "moot_memory_list")
        #expect(lists.count == 1)
        let args = QueuedResponseProtocol.arguments(of: lists[0])
        #expect(args["wing"] as? String == "Agentic Memory")
        #expect(args["limit"] as? Int == 200)
        #expect(args["room"] as? String == "harness-import/testslug/MEMORY.md", "exact file: room filter sent")
    }

    @Test("listMemories empty prefix returns empty without calling daemon")
    func listMemoriesEmptyPrefixReturnsEmpty() async throws {
        QueuedResponseProtocol.enqueue([])
        let client = makeQueuedClient()
        let records = try await client.listMemories(locationPrefix: "")
        #expect(records.isEmpty, "empty prefix must return empty list")
        #expect(QueuedResponseProtocol.recordedRequests.isEmpty)
    }

    @Test("listMemories leading slash normalized: same result as without slash")
    func listMemoriesLeadingSlashNormalized() async throws {
        QueuedResponseProtocol.enqueue([
            (200, kV2ListResponse),
            (200, kV2GetResponse),
        ])
        let client = makeQueuedClient()
        // Leading slash must be stripped; prefix "harness-import/testslug/MEMORY.md" matches.
        let records = try await client.listMemories(locationPrefix: "/harness-import/testslug/MEMORY.md")
        #expect(records.count == 1, "leading slash must be stripped; result same as without slash")
    }

    @Test("listMemories state=superseded sets isSuperseded=true")
    func listMemoriesSupersededFlag() async throws {
        let listWithSup = """
        {"jsonrpc":"2.0","id":1,"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"has_more":false,"memories":[{"memory_id":"test-id-sup","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"test-id-sup"}},"subject":"notes","provenance":"imported"}],"revision":"abc"}},"content":[]}}
        """.data(using: .utf8)!
        QueuedResponseProtocol.enqueue([
            (200, listWithSup),
            (200, kV2GetResponseSuperseded),
        ])
        let client = makeQueuedClient()
        let records = try await client.listMemories(locationPrefix: "harness-import/testslug/notes.md")
        #expect(records.count == 1)
        #expect(records[0].isSuperseded, "state=superseded must produce isSuperseded=true")
    }
}
