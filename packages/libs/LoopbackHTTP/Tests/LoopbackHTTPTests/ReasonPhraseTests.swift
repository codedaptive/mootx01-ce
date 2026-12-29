// ReasonPhraseTests.swift
//
// Contract C3: HTTPResponse.reason(_:) returns the RFC phrase for every status the
// library and its consumers emit, and "Unknown" for any other status. A status with no
// phrase must never be labelled "OK" on the wire. V3.wire checks the status line that
// send(fd:) actually writes.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("C3 reason phrases and the status line on the wire")
struct ReasonPhraseTests {

    @Test(
        "C3 each listed status maps to its reason phrase",
        arguments: [
            (200, "OK"), (201, "Created"), (202, "Accepted"), (204, "No Content"),
            (301, "Moved Permanently"), (302, "Found"), (304, "Not Modified"),
            (400, "Bad Request"), (401, "Unauthorized"), (403, "Forbidden"),
            (404, "Not Found"), (405, "Method Not Allowed"), (408, "Request Timeout"),
            (409, "Conflict"), (413, "Payload Too Large"), (415, "Unsupported Media Type"),
            (421, "Misdirected Request"), (429, "Too Many Requests"),
            (500, "Internal Server Error"), (501, "Not Implemented"), (502, "Bad Gateway"),
            (503, "Service Unavailable"), (504, "Gateway Timeout"),
        ]
    )
    func listedStatusPhrase(status: Int, phrase: String) {
        #expect(HTTPResponse.reason(status) == phrase, "status \(status) must read \"\(phrase)\"")
    }

    @Test("C3 a status outside the list maps to Unknown, never OK", arguments: [299, 418, 599, 999])
    func unlistedStatusIsUnknown(status: Int) {
        #expect(HTTPResponse.reason(status) == "Unknown", "status \(status) has no phrase in the list")
        #expect(HTTPResponse.reason(status) != "OK", "status \(status) must not be labelled OK")
    }

    @Test("V3.wire a 405 response writes its own phrase on the status line")
    func status405WireLine() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        HTTPResponse(status: 405).send(fd: pair.a)
        shutdown(pair.a, SHUT_WR)

        let wire = readAllUTF8(pair.b)
        #expect(wire.hasPrefix("HTTP/1.1 405 Method Not Allowed\r\n"))
    }
}
