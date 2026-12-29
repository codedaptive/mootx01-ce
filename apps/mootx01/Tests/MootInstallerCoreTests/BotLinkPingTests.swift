// BotLinkPingTests.swift
//
// MootInstallerCoreTests: the botLink ping operation against TransportStub.

import Foundation
import Testing

@testable import MootInstallerCore

// MARK: - Subcommand operations

@Suite("BotLink — ping")
struct BotLinkPingTests {

    @Test("ping shapes ok/transport/endpoint/estateId/build, exit 0, strict JSON")
    func pingSuccess() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult(
                "pong: estate  [797B75F6-9685-4050-90B7-8A10085CA456] is live — build 20260812180424/6bae5a30"))
        ])
        let outcome = await BotLink.ping(transport: stub.transport())
        #expect(outcome.exitCode == 0)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["ok"] as? Bool == true)
        #expect(obj["transport"] as? String == "http")
        #expect(obj["endpoint"] as? String == "http://127.0.0.1:4242")
        #expect(obj["estateId"] as? String == "797B75F6-9685-4050-90B7-8A10085CA456")
        #expect(obj["build"] as? String == "20260812180424/6bae5a30")
        #expect(obj["estate"] == nil, "empty estate name omitted")
        #expect(obj["toolCount"] == nil, "ping payload carries no toolCount — never invent")
        #expect(stub.requestCount == 1)
    }

    @Test("ping over stdio omits endpoint and attributes transport stdio")
    func pingStdioAttribution() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult("pong: estate w [X] is live — build b"))
        ])
        let outcome = await BotLink.ping(transport: stub.transport(kind: "stdio", endpoint: nil))
        #expect(outcome.exitCode == 0)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["transport"] as? String == "stdio")
        #expect(obj["endpoint"] == nil)
    }

    @Test("ping with isError:true exits 2 with the raw parseable result")
    func pingToolError() async throws {
        // The quiesced/unmounted estate paths return errorResult — real
        // runtime states. Exit 2 (not 0, not 1) is the load-bearing
        // distinction from a dead hop; stdout is the raw result, and it is
        // NOT the synthesized ok:true shape.
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult("estate quiesced — draining", isError: true))
        ])
        let outcome = await BotLink.ping(transport: stub.transport())
        #expect(outcome.exitCode == 2)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["isError"] as? Bool == true)
        #expect(obj["ok"] == nil, "the isError path must never emit the ok:true liveness shape")
    }

    @Test("ping with the three-line production payload keeps build exact (G-1)")
    func pingMultiLinePayloadBuildExact() async throws {
        let stub = TransportStub(responses: [
            response(id: 2, result: textResult("""
            pong: estate work [ABC-123] is live — build 20260812180424/6bae5a30
            version_skew: server 1.1.4 vs client 1.1.2
            update_available: 1.1.5
            """))
        ])
        let outcome = await BotLink.ping(transport: stub.transport())
        #expect(outcome.exitCode == 0)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["build"] as? String == "20260812180424/6bae5a30",
                "exact equality — advisories must not be swallowed into build")
        #expect(obj["estate"] as? String == "work")
        #expect(obj["estateId"] as? String == "ABC-123")
    }

    @Test("a dead transport exits 1 with {ok:false,error} on stdout")
    func pingTransportFailure() async throws {
        struct Dead: Error {}
        let transport = BotLinkTransport(kind: "http", endpoint: "http://127.0.0.1:4242") { _, _ in
            throw Dead()
        }
        let outcome = await BotLink.ping(transport: transport)
        #expect(outcome.exitCode == 1)
        let obj = try #require(try strictJSON(outcome) as? [String: Any])
        #expect(obj["ok"] as? Bool == false)
        #expect(obj["error"] is String)
    }
}
