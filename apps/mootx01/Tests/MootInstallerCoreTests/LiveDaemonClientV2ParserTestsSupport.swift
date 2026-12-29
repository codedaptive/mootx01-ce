// LiveDaemonClientV2ParserTestsSupport.swift
//
// Queued-session client and v2 fixture frames for LiveDaemonClientV2ParserTests.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

/// Makes a URLSession wired to QueuedResponseProtocol so tests never hit a network.
private func makeQueuedSession() -> URLSession {
    let config = URLSessionConfiguration.ephemeral
    config.protocolClasses = [QueuedResponseProtocol.self]
    config.timeoutIntervalForRequest = 5
    return URLSession(configuration: config)
}

func makeQueuedClient() -> LiveDaemonClient {
    LiveDaemonClient(baseURL: URL(string: "http://localhost:9999")!, session: makeQueuedSession())
}

// MARK: Fixture frames recorded from the v2 binaries

/// Bytes of a fixture under distribution/plugin/tests/fixtures/ (full JSON-RPC body).
func fixtureData(_ name: String) throws -> Data {
    // The repo root, five levels above this file (#filePath is absolute under every runner;
    // #file is short in Swift 6 and only worked when the test ran from the package folder).
    let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .appendingPathComponent("distribution/plugin/tests/fixtures/\(name)")
    return try Data(contentsOf: url)
}

/// `result.structuredContent.data` of a fixture frame.
func fixtureDataObject(_ frame: Data) throws -> [String: Any] {
    let json = try JSONSerialization.jsonObject(with: frame) as? [String: Any] ?? [:]
    let result = json["result"] as? [String: Any] ?? [:]
    let structured = result["structuredContent"] as? [String: Any] ?? [:]
    return structured["data"] as? [String: Any] ?? [:]
}

/// `(memory_id, subject)` of every row on a list page.
func pageRows(_ frame: Data) throws -> [(id: String, subject: String)] {
    let rows = try fixtureDataObject(frame)["memories"] as? [[String: Any]] ?? []
    return rows.compactMap { row in
        guard let id = row["memory_id"] as? String else { return nil }
        return (id, row["subject"] as? String ?? id)
    }
}

/// A `moot_memory_list` success frame for `rows` (v2 envelope shape).
func makeListFrame(rows: [[String: Any]], hasMore: Bool, nextCursor: String?) throws -> Data {
    var data: [String: Any] = ["memories": rows, "has_more": hasMore, "revision": "r1"]
    if let nextCursor { data["next_cursor"] = nextCursor }
    let frame: [String: Any] = [
        "jsonrpc": "2.0", "id": 1,
        "result": [
            "isError": false,
            "structuredContent": ["surface_version": "v2", "tool": "moot_memory_list", "data": data, "meta": [:]],
            "content": [["type": "text", "text": "Enumerated \(rows.count) memories."]],
        ] as [String: Any],
    ]
    return try JSONSerialization.data(withJSONObject: frame)
}

/// A synthesized `moot_memory_get` success frame answering `rows` in order at
/// `harness-import/bigslug/<subject>.md`. The recorded batch fixture holds 50
/// records that do not align with the 50-id chunks of the page fixtures, so
/// the paging tests synthesize every get body from the page ids.
private func makeGetFrame(rows: [(id: String, subject: String)]) throws -> Data {
    let memories: [[String: Any]] = rows.map { row in
        [
            "memory_id": row.id,
            "placement": ["wing": "Agentic Memory", "room": "harness-import/bigslug/\(row.subject).md"],
            "content": "# \(row.subject)\nbody \(row.subject)\n",
            "event_time": "2026-09-01T00:00:00Z",
            "state": "active",
            "subject": row.subject,
        ]
    }
    let frame: [String: Any] = [
        "jsonrpc": "2.0", "id": 1,
        "result": [
            "isError": false,
            "structuredContent": ["surface_version": "v2", "tool": "moot_memory_get", "data": ["memories": memories], "meta": [:]],
            "content": [["type": "text", "text": "Fetched \(rows.count) memories."]],
        ] as [String: Any],
    ]
    return try JSONSerialization.data(withJSONObject: frame)
}

/// Get frames for `rows` in chunks of 50, the client's batch size.
func makeGetFrames(rows: [(id: String, subject: String)]) throws -> [(Int, Data)] {
    var frames: [(Int, Data)] = []
    for offset in stride(from: 0, to: rows.count, by: 50) {
        let chunk = Array(rows[offset..<min(offset + 50, rows.count)])
        frames.append((200, try makeGetFrame(rows: chunk)))
    }
    return frames
}

/// The exact v2 refusal frame shape: HTTP 200, no JSON-RPC error, isError true.
func makeRefusalFrame(tool: String, code: String, message: String, retryable: Bool) -> Data {
    """
    {"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":"\(message)"}],"structuredContent":{"surface_version":"v2","tool":"\(tool)","error":{"code":"\(code)","message":"\(message)","retryable":\(retryable)},"meta":{}}}}
    """.data(using: .utf8)!
}

let kCursorStaleFrame = """
{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":"The inventory changed; restart moot_memory_list without the cursor."}],"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","error":{"code":"cursor_stale","message":"The inventory changed; restart moot_memory_list without the cursor.","retryable":true},"meta":{}}}}
""".data(using: .utf8)!

let kMemoryNotFoundFrame = makeRefusalFrame(
    tool: "moot_memory_get", code: "memory_not_found", message: "memory not found", retryable: false)
