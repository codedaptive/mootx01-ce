// BotLinkListTests.swift
//
// MootInstallerCoreTests: the botLink list operation and its cursor paging.

import Foundation
import Testing

@testable import MootInstallerCore

@Suite("BotLink — list")
struct BotLinkListTests {

    @Test("list follows nextCursor and emits ONE combined tools array")
    func listCoalescesCursors() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: [
                "tools": [["name": "moot_a", "description": "A", "inputSchema": ["type": "object"]]],
                "nextCursor": "page2",
            ]),
            response(id: 3, result: [
                "tools": [["name": "moot_b"]],
                "nextCursor": "page3",
            ]),
            response(id: 4, result: [
                "tools": [["name": "moot_c"]],
            ]),
        ])
        let outcome = await BotLink.list(transport: stub.transport())
        #expect(outcome.exitCode == 0)
        #expect(stub.requestCount == 3, "cursors are followed internally — the caller never loops")
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        let tools = try #require(obj["tools"] as? [[String: Any]])
        #expect(tools.map { $0["name"] as? String } == ["moot_a", "moot_b", "moot_c"])
    }

    @Test("single-page list emits the result object shape {tools:[…]}")
    func listSinglePage() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: ["tools": [["name": "moot_estate_ping"]]])
        ])
        let outcome = await BotLink.list(transport: stub.transport())
        #expect(outcome.exitCode == 0)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect((obj["tools"] as? [[String: Any]])?.count == 1)
    }

    @Test("a transport failure mid-pagination exits 1")
    func listTransportFailure() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: ["tools": [] as [[String: Any]], "nextCursor": "p2"])
            // Second page missing: stub returns nil → engine shapes exit 1.
        ])
        let outcome = await BotLink.list(transport: stub.transport())
        #expect(outcome.exitCode == 1)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["ok"] as? Bool == false)
    }
}
