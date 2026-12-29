// RequestParseTests.swift
//
// Request parsing, including RFC 9112 header rules, socket EOF/errors, and default byte caps.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private func readRequest(_ raw: String, large: Bool = false) throws -> HTTPRequest? {
    let pair = SocketPair()
    defer { close(pair.a); close(pair.b) }
    if large {
        // The synchronous writer needs room for the fixture; timeouts bound both sides
        // if the granted buffer is smaller or a read waits for more bytes.
        var size: Int32 = 262_144
        try #require(setsockopt(pair.a, SOL_SOCKET, SO_SNDBUF, &size, socklen_t(MemoryLayout<Int32>.size)) == 0)
        try #require(setsockopt(pair.b, SOL_SOCKET, SO_RCVBUF, &size, socklen_t(MemoryLayout<Int32>.size)) == 0)
        var timeout = timeval(tv_sec: 2, tv_usec: 0)
        try #require(setsockopt(pair.a, SOL_SOCKET, SO_SNDTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0)
        try #require(setsockopt(pair.b, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0)
        #if !canImport(Glibc)
        var noSigPipe: Int32 = 1
        try #require(setsockopt(pair.a, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size)) == 0)
        #endif
    }
    try #require(POSIXSocket.sendAll(pair.a, Data(raw.utf8)))
    try #require(shutdown(pair.a, SHUT_WR) == 0)
    return HTTPRequest.read(fd: pair.b)
}

@Suite("Request parsing and default caps")
struct RequestParseTests {
    @Test("request lines with fewer than two parts are rejected", arguments: ["\r\n\r\n"])
    func malformedRequestLine(raw: String) throws {
        #expect(try readRequest(raw) == nil)
    }

    @Test("header values are trimmed, names lowercased, last value wins, and query splits at the first question mark")
    func normalizedHeadersAndFirstQuerySeparator() throws {
        let parsed = try readRequest("GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nAnother:  value  \r\n\r\n")
        let request = try #require(parsed)
        #expect(request.path == "/p")
        #expect(request.query == "a=1?b=2")
        #expect(request.headers == ["x-thing": "last value", "another": "value"])
    }

    @Test("the head splits on Unicode scalars, not Characters", arguments: [
        // V20-1
        ("V20-1", "GET / HTTP/1.1\r\nHost:\u{0301}evil.example.com\r\n\r\n", "GET", "/", "", Optional("host"), Optional("\u{0301}evil.example.com")),
        // V20-2
        ("V20-2", "GET / HTTP/1.1\r\nHost: \u{0301}evil.example.com\r\n\r\n", "GET", "/", "", Optional("host"), Optional("\u{0301}evil.example.com")),
        // V20-3
        ("V20-3", "GET \u{0301}/x HTTP/1.1\r\n\r\n", "GET", "\u{0301}/x", "", Optional<String>.none, Optional<String>.none),
        // V20-4
        ("V20-4", "GET /p?\u{0301}a=1 HTTP/1.1\r\n\r\n", "GET", "/p", "\u{0301}a=1", Optional<String>.none, Optional<String>.none),
    ])
    func headSplitsOnUnicodeScalars(
        id: String, raw: String, method: String, path: String, query: String, name: String?, value: String?
    ) throws {
        let parsed = try readRequest(raw)
        let request = try #require(parsed)
        #expect(Array(request.method.unicodeScalars) == Array(method.unicodeScalars))
        #expect(Array(request.path.unicodeScalars) == Array(path.unicodeScalars))
        #expect(Array(request.query.unicodeScalars) == Array(query.unicodeScalars))
        if let name, let value {
            #expect(request.headers.count == 1)
            let header = try #require(request.headers.first { Array($0.key.unicodeScalars) == Array(name.unicodeScalars) })
            #expect(Array(header.value.unicodeScalars) == Array(value.unicodeScalars))
        } else {
            #expect(request.headers.isEmpty)
        }
    }

    @Test("a bare CR or LF in the head is refused", arguments: [
        // VLF-1
        ("VLF-1", "GET / HTTP/1.1\r\nX: a\nHost: evil\r\n\r\n"),
        // VCR-1
        ("VCR-1", "GET / HTTP/1.1\r\nX: a\rHost: evil\r\n\r\n"),
        // VLF-2
        ("VLF-2", "GET / HTTP/1.1\nHost: x\r\n\r\n"),
        // VCR-2
        ("VCR-2", "GET /\r HTTP/1.1\r\n\r\n"),
        // VLF-3
        ("VLF-3", "GET / HTTP/1.1\r\nX: a\n\r\n\r\n"),
        // VCR-3
        ("VCR-3", "GET / HTTP/1.1\r\nX: a\r\r\n\r\n"),
    ])
    func bareCRorLFInHeadIsRefused(id: String, raw: String) throws {
        #expect(try readRequest(raw) == nil)
    }

    @Test("malformed header lines are refused", arguments: [
        "GET / HTTP/1.1\r\nHost :x\r\n\r\n",          // (a) RFC 9112 §5.1: SP before colon
        "GET / HTTP/1.1\r\nHost\t:x\r\n\r\n",         // (a) RFC 9112 §5.1: HTAB before colon
        "GET / HTTP/1.1\r\nHost \t:x\r\n\r\n",        // (a) RFC 9112 §5.1: SP and HTAB before colon
        "GET / HTTP/1.1\r\n:x\r\n\r\n",              // (b) RFC 9110 §5.1: empty name
        "GET / HTTP/1.1\r\n Host: x\r\n\r\n",        // (c) RFC 9112 §5.2: leading SP
        "GET / HTTP/1.1\r\n\tHost: x\r\n\r\n",       // (c) RFC 9112 §5.2: leading HTAB
        "GET / HTTP/1.1\r\nHost: a\r\n b\r\n\r\n",  // (c) RFC 9112 §5.2: folded continuation
    ])
    func malformedHeaderLinesAreRefused(raw: String) throws {
        #expect(try readRequest(raw) == nil)
    }

    @Test("header values trim SP and HTAB only")
    func headerValuesTrimSPAndHTABOnly() throws {
        let parsed = try readRequest("GET / HTTP/1.1\r\nX-Pad:  \t\u{00A0}v\u{3000}\t \r\n\r\n")
        let request = try #require(parsed)
        #expect(request.headers["x-pad"] == "\u{00A0}v\u{3000}")
    }

    @Test("bytes after headers are discarded without a positive Content-Length", arguments: ["", "Content-Length: 0\r\n"])
    func unannouncedBodyIsEmpty(lengthHeader: String) throws {
        let parsed = try readRequest("POST / HTTP/1.1\r\n" + lengthHeader + "\r\nextra")
        let request = try #require(parsed)
        #expect(request.body.isEmpty)
    }

    @Test("default header cap accepts 65536 bytes and rejects 65537 bytes", arguments: [65_536, 65_537])
    func defaultHeaderCap(size: Int) throws {
        let prefix = "GET / HTTP/1.1\r\nX-Pad: "
        let suffix = "\r\n\r\n"
        let raw = prefix + String(repeating: "p", count: size - prefix.utf8.count - suffix.utf8.count) + suffix
        #expect(raw.utf8.count == size)
        let request = try readRequest(raw, large: true)
        if size == 65_536 {
            #expect(request?.path == "/")
        } else {
            #expect(request == nil)
        }
    }

    @Test("default body cap truncates a 65537-byte declared body to 65536 bytes")
    func defaultBodyCap() throws {
        let body = String(repeating: "x", count: 65_537)
        let parsed = try readRequest("POST / HTTP/1.1\r\nContent-Length: 65537\r\n\r\n" + body, large: true)
        let request = try #require(parsed)
        #expect(request.body == Data(repeating: 120, count: 65_536))
        #expect(request.contentLength == 65_537)
        #expect(request.isBodyTruncated)
    }

    @Test("recv returns nil on an invalid fd and empty data at EOF")
    func recvErrorAndEOF() {
        #expect(POSIXSocket.recv(-1, max: 1) == nil)
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        #expect(shutdown(pair.a, SHUT_WR) == 0)
        #expect(POSIXSocket.recv(pair.b, max: 1) == Data())
    }

    @Test("missing authorization and origin and non-Bearer authorization yield nil")
    func missingConvenienceHeaders() {
        let absent = HTTPRequest(method: "GET", path: "/", query: "", headers: [:], body: Data())
        let basic = HTTPRequest(method: "GET", path: "/", query: "", headers: ["authorization": "Basic abc"], body: Data())
        #expect(absent.bearerToken == nil)
        #expect(absent.origin == nil)
        #expect(basic.bearerToken == nil)
    }
}
