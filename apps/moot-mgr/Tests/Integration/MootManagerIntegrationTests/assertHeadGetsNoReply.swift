// assertHeadGetsNoReply.swift
//
// Asserts a raw request head gets no reply: no status line, headers or body, and the
// connection ends with EOF or a reset. A valid GET /api/server on a new connection
// to the same listener is then answered 200.

import Foundation
import Testing
@testable import MootManager

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

func assertHeadGetsNoReply(id: String, raw: String) async throws {
    let (host, port) = try await gateStartHost()
    defer { Task { await host.stop() } }
    let request = raw.replacingOccurrences(of: "{port}", with: String(port))
    let reply = try await gateExchange(port: port, request: Array(request.utf8))
    #expect(reply.status == -1, "\(id): status \(reply.status), expected no reply; errno \(reply.readErrno)")
    #expect(reply.headerBlock.isEmpty, "\(id): unexpected headers \(reply.headerBlock)")
    #expect(reply.body.isEmpty, "\(id): unexpected body \(reply.body)")
    #expect(reply.readErrno == 0 || reply.readErrno == ECONNRESET,
            "\(id): expected EOF or reset, got errno \(reply.readErrno)")

    let next = try await gateExchange(port: port, request: gateRequest(
        "GET", "/api/server", headers: [gateLoopbackHost(port)]))
    #expect(next.status == 200, "\(id): next valid request status \(next.status), expected 200")
}
