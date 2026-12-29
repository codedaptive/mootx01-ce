// HTTPRequestGateContentLengthTests.swift
//
// Before the gate, an invalid Content-Length or differing repeated values get no
// response and the connection closes, because LoopbackHTTP's read returns nil.

import Foundation
import Testing
@testable import MootManager

@Suite("HTTP request gate — Content-Length")
struct HTTPRequestGateContentLengthTests {
    /// Absent and numerically agreeing lengths let the control verb run without CORS.
    /// Twin of Rust `absent_or_agreeing_content_length_runs_the_verb`.
    @Test(arguments: [
        ("absent", "", ""),
        ("5 then 005", "Content-Length: 5\r\nContent-Length: 005\r\n", "hello"),
    ])
    func absentOrAgreeingContentLengthRunsTheVerb(id: String, lines: String, body: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let raw = "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1:\(port)\r\n\(gateAuth.0): \(gateAuth.1)\r\n\(lines)Connection: close\r\n\r\n\(body)"
        let reply = try await gateExchange(port: port, request: Array(raw.utf8))
        #expect(reply.status == 200, "\(id): status \(reply.status)")
        #expect(reply.body.contains("\"ok\":true"), "\(id): body \(reply.body)")
        #expect(!reply.hasHeader("access-control-allow-origin"), "\(id): unexpected CORS header")
    }

    /// ContentLength.parse rejects invalid values; RFC 9112 §6.3 rejects differing repeats.
    /// Twin of Rust `invalid_or_differing_content_length_gets_no_reply`: no reply, then service continues.
    @Test(arguments: [
        ("CL -5", "Content-Length: -5"),
        ("CL abc", "Content-Length: abc"),
        ("CL 5 then 6", "Content-Length: 5\r\nContent-Length: 6"),
    ])
    func invalidOrDifferingContentLengthGetsNoReply(id: String, lines: String) async throws {
        let raw = "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer \(gateToken)\r\n\(lines)\r\n\r\n"
        try await assertHeadGetsNoReply(id: id, raw: raw)
    }
}
