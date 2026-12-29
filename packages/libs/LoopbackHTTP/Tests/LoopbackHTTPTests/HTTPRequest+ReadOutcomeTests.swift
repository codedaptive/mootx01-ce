// HTTPRequest+ReadOutcomeTests.swift
// Request outcomes and accepted body fields over a connected socketpair.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("HTTPRequest read outcome")
struct HTTPRequestReadOutcomeTests {
    @Test("outcome kind", arguments: [
        ("RO-1", Data("GET / HTTP/1.1\r\n\r\n".utf8), 65536, "request"),
        ("RO-2", Data("POST / HTTP/1.1\r\nContent-Length: 0\r\n\r\n".utf8), 65536, "request"),
        ("RO-3", Data("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello".utf8), 65536, "request"),
        ("RO-4", Data("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 005\r\n\r\nhello".utf8), 65536, "request"),
        ("RO-5", Data("POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-6", Data("POST / HTTP/1.1\r\nContent-Length: +5\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-7", Data("POST / HTTP/1.1\r\nContent-Length: abc\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-8", Data("POST / HTTP/1.1\r\nContent-Length: \r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-9", Data("POST / HTTP/1.1\r\nContent-Length: 5 5\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-10", Data("POST / HTTP/1.1\r\nContent-Length: 9223372036854775808\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-11", Data("POST / HTTP/1.1\r\nContent-Length: \u{00A0}5\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-12", Data("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello!".utf8), 65536, "refused(400)"),
        ("RO-13", Data("GET\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-14", Data("GET / HTTP/1.1\r\n folded: x\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-15", Data("GET / HTTP/1.1\r\nHo st: x\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-16", Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-17", Data("GET / HTTP/1.1\rHost: x\r\n\r\n".utf8), 65536, "refused(400)"),
        ("RO-18", invalidUTF8Head, 65536, "refused(400)"),
        ("RO-19", Data(), 65536, "closed"),
        ("RO-20", Data("GET / HTTP/1.1\r\nHost: x".utf8), 65536, "closed"),
        ("RO-21", Data("GET / HTTP/1.1\r\n\r\n".utf8), 8, "closed"),
    ] as [(String, Data, Int, String)])
    func outcomeKind(id: String, raw: Data, maxHeaderBytes: Int, expected: String) throws {
        #expect(try outcomeLabel(readOutcome(raw, maxHeaderBytes: maxHeaderBytes)) == expected, "\(id)")
    }

    @Test("accepted request body fields", arguments: [
        ("RO-1", "GET / HTTP/1.1\r\n\r\n", 0, ""),
        ("RO-3", "POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello", 5, "hello"),
        ("RO-4", "POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 005\r\n\r\nhello", 5, "hello"),
    ])
    func acceptedRequestFields(id: String, raw: String, length: Int, body: String) throws {
        guard case .request(let request) = try readOutcome(Data(raw.utf8)) else {
            Issue.record("\(id): expected request")
            return
        }
        #expect(request.contentLength == length, "\(id)")
        #expect(request.body == Data(body.utf8), "\(id)")
    }
}
