// HTTPRequest+ParseHeadThrowingTests.swift
// Typed refusals and accepted complete heads.

import Foundation
import Testing
@testable import LoopbackHTTP

@Suite("HTTPRequest parseHeadThrowing")
struct HTTPRequestParseHeadThrowingTests {
    @Test("head parsing", arguments: [
        ("PH-X1", Data("GET / HTTP/1.1\r\nA: ".utf8) + Data([0xFF]) + Data("\r\n\r\n".utf8), .notUTF8),
        ("PH-X2", Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8), .bareLF),
        ("PH-X3", Data("GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n".utf8), .bareCR),
        ("PH-X4", Data("GET\r\n\r\n".utf8), .shortRequestLine),
        ("PH-X5", Data("GET / HTTP/1.1\r\nA: b\r\n c\r\n\r\n".utf8), .obsFold),
        ("PH-X6", Data("GET / HTTP/1.1\r\nHo st: x\r\n\r\n".utf8), .invalidFieldName),
        ("PH-X7", Data("POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n".utf8), .invalidContentLength),
        ("PH-X8", Data("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\n".utf8), .differingContentLength),
        ("PH-X9", Data("GET / HTTP/1.1\r\nHost: x\r\n".utf8), .missingTerminator),
        ("PT-1", Data("GET /p?a=1 HTTP/1.1\r\nHost: example\r\nContent-Length: 5\r\n\r\n".utf8), nil),
        ("PT-2", Data("GET / HTTP/1.1\nHo st: x\r\n\r\n".utf8), .bareLF),
    ] as [(String, Data, HTTPHeadRefusal?)])
    func parseHeadThrowing(id: String, head: Data, refusal: HTTPHeadRefusal?) throws {
        if let refusal {
            #expect(throws: refusal) { try HTTPRequest.parseHeadThrowing(head) }
            return
        }
        let request = try HTTPRequest.parseHeadThrowing(head)
        #expect(request.method == "GET")
        #expect(request.path == "/p")
        #expect(request.query == "a=1")
        #expect(request.headers == ["host": "example", "content-length": "5"])
        #expect(request.contentLength == 5)
        #expect(request.body.isEmpty)
    }
}
