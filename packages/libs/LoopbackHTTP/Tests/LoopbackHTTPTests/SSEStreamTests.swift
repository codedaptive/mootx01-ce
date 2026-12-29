// SSEStreamTests.swift
//
// LoopbackHTTP wire contract: SSE framing over a socketpair.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension LoopbackHTTPTests {

    @Test("SSE stream writes the event-stream head then data frames")
    func sseFraming() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let sse = SSEStream(fd: pair.a)
        #expect(sse.writeHead() == true)
        #expect(sse.send(#"{"e":1}"#) == true)
        close(pair.a)

        let wire = readAllUTF8(pair.b)
        #expect(wire.contains("Content-Type: text/event-stream\r\n"))
        #expect(wire.contains("Cache-Control: no-cache\r\n"))
        #expect(wire.contains("Connection: keep-alive\r\n"))
        #expect(wire.hasSuffix("data: {\"e\":1}\n\n"))
    }
}
