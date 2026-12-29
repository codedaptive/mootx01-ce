// HTTPResponseTests.swift
//
// LoopbackHTTP wire contract: the notFound response on the wire.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension LoopbackHTTPTests {

    @Test("notFound is a 404 JSON response")
    func responseNotFound() {
        let pair = SocketPair()
        defer { close(pair.b) }
        HTTPResponse.notFound.send(fd: pair.a)
        close(pair.a)

        let wire = readAllUTF8(pair.b)
        #expect(wire.hasPrefix("HTTP/1.1 404 Not Found\r\n"))
        #expect(wire.contains("Content-Type: application/json\r\n"))
        #expect(wire.contains(#"{"error":"not_found"}"#))
    }
}
