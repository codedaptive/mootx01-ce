// HTTPResponse+SendTests.swift
//
// LoopbackHTTP wire contract: buffered-response framing over a socketpair.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension LoopbackHTTPTests {

    @Test("buffered response writes status line, headers, and body")
    func responseSend() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let resp = HTTPResponse.json(status: 200, body: Data(#"{"ok":true}"#.utf8))
        resp.send(fd: pair.a)
        close(pair.a)  // EOF for readAll

        let wire = readAllUTF8(pair.b)
        #expect(wire.hasPrefix("HTTP/1.1 200 OK\r\n"))
        #expect(wire.contains("Content-Type: application/json\r\n"))
        #expect(wire.contains("Content-Length: 11\r\n"))
        #expect(wire.contains("Connection: close\r\n"))
        #expect(wire.hasSuffix("\r\n\r\n{\"ok\":true}"))
    }
}
