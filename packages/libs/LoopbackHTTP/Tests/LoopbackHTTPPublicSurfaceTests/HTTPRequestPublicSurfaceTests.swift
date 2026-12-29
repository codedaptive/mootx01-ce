// HTTPRequestPublicSurfaceTests.swift
//
// Public HTTPRequest whitespace, Content-Length parsing, read outcomes, parseHead,
// parseHeadThrowing, bareLineBreak, HTTPHeadRefusal and isFieldNameToken are usable
// by clients importing LoopbackHTTP without @testable.

import Testing
import Foundation
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("HTTPRequest public surface")
struct HTTPRequestPublicSurfaceTests {
    @Test("headerOWS is SP and HTAB only", arguments: [
        (" ", true),         // SP
        ("\t", true),        // HTAB
        ("\u{00A0}", false), // NO-BREAK SPACE
        ("\u{3000}", false), // IDEOGRAPHIC SPACE
        ("\n", false),       // LF
        ("\r", false),       // CR
        ("\u{000B}", false), // VT
        ("\u{000C}", false), // FF
    ] as [(Unicode.Scalar, Bool)])
    func headerOWSMembers(scalar: Unicode.Scalar, expected: Bool) {
        #expect(HTTPRequest.headerOWS.contains(scalar) == expected)
    }

    @Test("ContentLength is public")
    func contentLengthIsPublic() {
        #expect(ContentLength.parse(nil) == .absent)
        #expect(ContentLength.parse("5") == .length(5))
        #expect(ContentLength.parse("x") == .invalid)
    }

    @Test("parseHead is public")
    func parseHeadIsPublic() {
        guard case let .request(request) = HTTPRequest.parseHead(Data("GET / HTTP/1.1\r\n\r\n".utf8)) else {
            Issue.record("expected request")
            return
        }
        #expect(request.method == "GET")
    }

    @Test("typed head parsing is public")
    func typedHeadParsingIsPublic() throws {
        let head = Data("GET / HTTP/1.1\r\n\r\n".utf8)
        #expect(try HTTPRequest.parseHeadThrowing(head).method == "GET")
        #expect(HTTPRequest.bareLineBreak(in: head, partial: false) == nil)
        let refusal: HTTPHeadRefusal = .bareLF
        #expect(HTTPRequest.bareLineBreak(in: Data("\n".utf8), partial: true) == refusal)
        #expect(throws: refusal) {
            try HTTPRequest.parseHeadThrowing(Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8))
        }
    }

    @Test("isFieldNameToken is public")
    func isFieldNameTokenIsPublic() {
        #expect(HTTPRequest.isFieldNameToken("Host".unicodeScalars))
        #expect(!HTTPRequest.isFieldNameToken("Ho st".unicodeScalars))
    }

    @Test("readOutcome is public")
    func readOutcomeIsPublic() throws {
        var fds: [Int32] = [0, 0]
        try #require(socketpair(AF_UNIX, SOCK_STREAM, 0, &fds) == 0)
        defer { close(fds[0]); close(fds[1]) }
        let raw = Data("POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n".utf8)
        let written = raw.withUnsafeBytes { bytes in
            write(fds[0], bytes.baseAddress, bytes.count)
        }
        try #require(written == raw.count)
        try #require(shutdown(fds[0], SHUT_WR) == 0)
        _ = HTTPRequest.readOutcome(fd: fds[1])
    }
}
