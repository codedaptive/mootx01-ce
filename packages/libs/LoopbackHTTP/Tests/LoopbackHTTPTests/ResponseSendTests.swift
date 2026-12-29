// ResponseSendTests.swift
//
// SPEC §5: buffered responses have deterministic framing, override Content-Length
// regardless of caller casing, and assets carry Cache-Control: no-store.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("Buffered response framing and assets")
struct ResponseSendTests {
    @Test("response overrides Content-Length and orders every wire header")
    func responseWireOrderAndLength() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let response = HTTPResponse(status: 201, headers: [
            "Content-Type": "text/plain",
            "Content-Length": "999",
            "X-B": "last",
            "Connection": "keep-alive",
            "A-First": "first"
        ], body: Data("hé".utf8))
        response.send(fd: pair.a)
        close(pair.a)
        #expect(readAllUTF8(pair.b) == "HTTP/1.1 201 Created\r\n" +
            "Content-Type: text/plain\r\n" +
            "Content-Length: 3\r\n" +
            "A-First: first\r\n" +
            "Connection: keep-alive\r\n" +
            "X-B: last\r\n" +
            "Connection: close\r\n\r\nhé")
    }

    @Test("response overrides lowercase content-length")
    func responseOverridesLowercaseContentLength() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let response = HTTPResponse(status: 200, headers: [
            "Content-Type": "text/plain",
            "content-length": "999",
            "x-Custom": "value"
        ], body: Data("hé".utf8))
        response.send(fd: pair.a)
        close(pair.a)
        #expect(readAllUTF8(pair.b) == "HTTP/1.1 200 OK\r\n" +
            "Content-Type: text/plain\r\n" +
            "Content-Length: 3\r\n" +
            "x-Custom: value\r\n" +
            "Connection: close\r\n\r\nhé")
    }

    @Test("response overrides uppercase CONTENT-LENGTH")
    func responseOverridesUppercaseContentLength() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let response = HTTPResponse(status: 200, headers: [
            "Content-Type": "text/plain",
            "CONTENT-LENGTH": "999"
        ], body: Data("hé".utf8))
        response.send(fd: pair.a)
        close(pair.a)
        #expect(readAllUTF8(pair.b) == "HTTP/1.1 200 OK\r\n" +
            "Content-Type: text/plain\r\n" +
            "Content-Length: 3\r\n" +
            "Connection: close\r\n\r\nhé")
    }

    @Test("response overrides multiple Content-Length casings")
    func responseOverridesMultipleContentLengthCasings() {
        let pair = SocketPair()
        defer { close(pair.b) }
        let response = HTTPResponse(status: 200, headers: [
            "Content-Type": "text/plain",
            "Content-Length": "999",
            "content-length": "7"
        ], body: Data("hé".utf8))
        response.send(fd: pair.a)
        close(pair.a)
        #expect(readAllUTF8(pair.b) == "HTTP/1.1 200 OK\r\n" +
            "Content-Type: text/plain\r\n" +
            "Content-Length: 3\r\n" +
            "Connection: close\r\n\r\nhé")
    }

    @Test("asset returns a 200 response with its content type, no-store, and body")
    func assetValues() {
        let body = Data("asset".utf8)
        let response = HTTPResponse.asset(contentType: "text/css", body: body)
        #expect(response.status == 200)
        #expect(response.headers["Content-Type"] == "text/css")
        #expect(response.headers["Cache-Control"] == "no-store")
        #expect(response.body == body)
    }
}
