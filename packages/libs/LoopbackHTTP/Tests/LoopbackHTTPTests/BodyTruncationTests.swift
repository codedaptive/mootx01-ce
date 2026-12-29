// BodyTruncationTests.swift
//
// HTTPRequest exposes the declared Content-Length and whether the body it holds is shorter.
//
// - `contentLength` is the declared Content-Length. It is 0 when the header is absent or
//   declares zero. An invalid Content-Length, or a repeat
//   that differs, refuses the request, and `read` returns nil.
// - `isBodyTruncated` is true when `contentLength > body.count`. The body is capped at
//   maxBodyBytes and can also end early at EOF, so the declared length and the held body can
//   differ. The property only reports the mismatch; it does not change what read returns.
//
// A body capped at maxBodyBytes or cut short by EOF still yields a request rather than nil.
//
// Every writer here ends its side with shutdown(SHUT_WR), so a read under test always
// returns: either the request is complete, or the reader sees EOF.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("C2 HTTPRequest.contentLength and isBodyTruncated")
struct BodyTruncationTests {

    @Test("C2 a body cut by maxBodyBytes reports the declared length and is truncated")
    func cappedBodyIsTruncated() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = "POST /cap HTTP/1.1\r\nContent-Length: 10\r\n\r\n" + "0123456789"
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b, maxBodyBytes: 4)
        #expect(req != nil, "a body cut short by the cap still returns a request")
        #expect(req?.body.count == 4, "the body is capped at maxBodyBytes")
        #expect(req?.contentLength == 10, "contentLength is the declared Content-Length, not the capped size")
        #expect(req?.isBodyTruncated == true)
    }

    @Test("C2 a body that matches its Content-Length is not truncated")
    func fullBodyIsNotTruncated() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = "POST /full HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello"
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b)
        #expect(req != nil)
        #expect(req?.body == Data("hello".utf8))
        #expect(req?.contentLength == 5)
        #expect(req?.isBodyTruncated == false)
    }

    @Test("C2 a body cut short by EOF is returned as read and reports truncation")
    func eofShortBodyIsTruncated() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        // Declares 10 bytes, sends 3, then the writer closes its side.
        let raw = "POST /short HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc"
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b)
        #expect(req != nil, "an EOF-short body still returns a request, not nil")
        #expect(req?.body == Data("abc".utf8))
        #expect(req?.contentLength == 10)
        #expect(req?.isBodyTruncated == true)
    }

    @Test("C2 a GET with no Content-Length reports contentLength 0 and is not truncated")
    func getWithoutContentLength() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = "GET /plain HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b)
        #expect(req != nil)
        #expect(req?.contentLength == 0)
        #expect(req?.isBodyTruncated == false)
    }

    @Test("invalid or conflicting Content-Length makes read return nil", arguments: [
        "Content-Length: -5",
        "Content-Length: abc",
        "Content-Length: 5\r\nContent-Length: 6",
    ])
    func invalidContentLengthIsRefused(headers: String) throws {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = "POST /bad-length HTTP/1.1\r\n\(headers)\r\n\r\nhello!"
        try #require(POSIXSocket.sendAll(pair.a, Data(raw.utf8)))
        try #require(shutdown(pair.a, SHUT_WR) == 0)

        #expect(HTTPRequest.read(fd: pair.b) == nil)
    }

    @Test("C2 the 5-argument initializer still compiles and reports contentLength 0")
    func fiveArgumentInitDefaultsContentLength() {
        let req = HTTPRequest(method: "GET", path: "/", query: "", headers: [:], body: Data())
        #expect(req.contentLength == 0)
        #expect(req.isBodyTruncated == false)
    }

    @Test("C2 the contentLength initializer parameter is stored and drives isBodyTruncated")
    func contentLengthParameterIsStored() {
        // A caller that builds a request by hand, with no socket, declares the length
        // directly; an empty body against a declared 10 is truncated.
        let req = HTTPRequest(
            method: "POST",
            path: "/manual",
            query: "",
            headers: [:],
            body: Data(),
            contentLength: 10
        )
        #expect(req.contentLength == 10)
        #expect(req.isBodyTruncated == true)
    }
}
