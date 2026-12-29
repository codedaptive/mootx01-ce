// BotLinkRpcTests.swift
//
// MootInstallerCoreTests: the botLink rpc escape hatch (verbatim frames).

import Foundation
import Testing

@testable import MootInstallerCore

@Suite("BotLink — rpc")
struct BotLinkRpcTests {

    @Test("an id-bearing frame is forwarded verbatim and the response frame comes back whole")
    func rpcFrameRoundTrip() async throws {
        let stub = TransportStub(responses: [
            response(id: 9, result: textResult("ok"))
        ])
        let frame = #"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"moot_estate_ping","arguments":{}}}"#
        let outcome = await BotLink.rpc(frame: frame, transport: stub.transport())
        #expect(outcome.exitCode == 0)
        #expect(stub.sentFrames.first == frame, "caller bytes are forwarded verbatim, never re-encoded")
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["jsonrpc"] as? String == "2.0", "stdout is the whole response FRAME, not the unwrapped result")
    }

    @Test("a notification frame yields empty stdout and exit 0")
    func rpcNotification() async {
        let stub = TransportStub(responses: [nil])
        let frame = #"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{}}"#
        let outcome = await BotLink.rpc(frame: frame, transport: stub.transport())
        #expect(outcome.exitCode == 0)
        #expect(outcome.stdoutJSON == nil, "a notification produces NO stdout")
    }

    @Test("a malformed frame is usage error: exit 64, nothing sent")
    func rpcMalformedFrame() async throws {
        let stub = TransportStub(responses: [])
        let outcome = await BotLink.rpc(frame: "{not json", transport: stub.transport())
        #expect(outcome.exitCode == 64)
        #expect(stub.requestCount == 0, "a frame that does not parse is never forwarded")
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["ok"] as? Bool == false)
    }

    @Test("a response with a JSON-RPC error member exits 1, frame still on stdout")
    func rpcErrorMember() async throws {
        let stub = TransportStub(responses: [
            ["jsonrpc": "2.0", "id": 4, "error": ["code": -32600, "message": "invalid"]]
        ])
        let frame = #"{"jsonrpc":"2.0","id":4,"method":"bogus"}"#
        let outcome = await BotLink.rpc(frame: frame, transport: stub.transport())
        #expect(outcome.exitCode == 1)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["error"] is [String: Any], "the error frame itself is the stdout value")
    }

    @Test("a result carrying isError:true exits 2 through rpc as well")
    func rpcIsErrorExit2() async {
        let stub = TransportStub(responses: [
            response(id: 5, result: textResult("failed", isError: true))
        ])
        let frame = #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"moot_x","arguments":{}}}"#
        let outcome = await BotLink.rpc(frame: frame, transport: stub.transport())
        #expect(outcome.exitCode == 2)
    }
}
