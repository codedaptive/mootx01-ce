// BotLinkCallTests.swift
//
// MootInstallerCoreTests: the botLink call operation and its exit codes.

import Foundation
import Testing

@testable import MootInstallerCore

@Suite("BotLink — call")
struct BotLinkCallTests {

    @Test("call prepends moot_ and prints the raw result object, exit 0")
    func callSuccess() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult("found 3 candidate memories, one per line"))
        ])
        let outcome = await BotLink.call(
            verb: "memory_search",
            arguments: ["query": "x", "limit": 3],
            transport: stub.transport()
        )
        #expect(outcome.exitCode == 0)
        let sent = try #require(stub.sentFrames.first)
        #expect(sent.contains(#""name":"moot_memory_search""#) || sent.contains(#""moot_memory_search""#),
                "the verb gains the moot_ prefix exactly as query does")
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["content"] is [Any], "stdout is the raw result object — not unwrapped")
        #expect(obj["isError"] as? Bool == false)
    }

    @Test("call with isError:true exits 2 and stdout stays parseable")
    func callToolErrorExit2() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult("no such tool", isError: true))
        ])
        let outcome = await BotLink.call(verb: "nope", arguments: [:], transport: stub.transport())
        #expect(outcome.exitCode == 2)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["isError"] as? Bool == true)
    }

    @Test("a JSON-RPC error member exits 1 with shaped stdout")
    func callProtocolErrorExit1() async throws {
        let stub = TransportStub(responses: [
            ["jsonrpc": "2.0", "id": 2, "error": ["code": -32601, "message": "method not found"]]
        ])
        let outcome = await BotLink.call(verb: "x", arguments: [:], transport: stub.transport())
        #expect(outcome.exitCode == 1)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["ok"] as? Bool == false)
    }
}
