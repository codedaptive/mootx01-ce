// HTTPRequest+ReadTests.swift
//
// LoopbackHTTP wire contract: request parsing over a socketpair.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension LoopbackHTTPTests {

    @Test("parses a GET with query, headers, and the convenience accessors")
    func parseGet() {
        let pair = SocketPair()
        defer { close(pair.b) }  // `a` is closed below to signal EOF — never twice
        let raw = "GET /api/events?stream=1 HTTP/1.1\r\n" +
            "Host: 127.0.0.1\r\n" +
            "Accept: text/event-stream\r\n" +
            "Origin: http://localhost:7077\r\n" +
            "Authorization: Bearer abc123\r\n\r\n"
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        close(pair.a)  // EOF so read() terminates if it needs more

        let req = HTTPRequest.read(fd: pair.b)
        #expect(req != nil)
        #expect(req?.method == "GET")
        #expect(req?.path == "/api/events")
        #expect(req?.query == "stream=1")
        #expect(req?.wantsEventStream == true)
        #expect(req?.origin == "http://localhost:7077")
        #expect(req?.bearerToken == "abc123")
    }

    @Test("reads a POST body up to Content-Length")
    func parsePostBody() {
        let pair = SocketPair()
        defer { close(pair.b) }  // `a` is closed below to signal EOF — never twice
        let body = #"{"seconds":3600}"#
        let raw = "POST /api/control/retention HTTP/1.1\r\n" +
            "Content-Length: \(body.utf8.count)\r\n\r\n" + body
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        close(pair.a)

        let req = HTTPRequest.read(fd: pair.b)
        #expect(req?.method == "POST")
        #expect(req?.path == "/api/control/retention")
        #expect(req.map { String(data: $0.body, encoding: .utf8) } == body)
    }
}
