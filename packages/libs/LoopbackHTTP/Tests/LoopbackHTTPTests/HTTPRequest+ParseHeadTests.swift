// HTTPRequest+ParseHeadTests.swift
// Pure parsing of complete HTTP request heads.

import Foundation
import Testing
@testable import LoopbackHTTP

@Suite("HTTPRequest parseHead")
struct HTTPRequestParseHeadTests {
    @Test("accepted heads", arguments: [
        ("PH-1", Data("GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\n".utf8),
         "GET", "/p", "a=1?b=2", ["x-thing": "last value", "content-length": "5"], 5),
        ("PH-2", Data("GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8),
         "GET", "/", "", ["a": "b"], 0),
        ("PH-3", Data("GET / HTTP/1.1\r\nHost:\u{0301}x\r\n\r\n".utf8),
         "GET", "/", "", ["host": "\u{0301}x"], 0),
        ("PH-4", Data("GET  /x  HTTP/1.1\r\n\r\n".utf8),
         "GET", "/x", "", [:], 0),
        ("PH-5", Data("!GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8).dropFirst(),
         "GET", "/", "", ["a": "b"], 0),
    ])
    func acceptedHeads(
        id: String, head: Data, method: String, path: String, query: String,
        headers: [String: String], contentLength: Int
    ) {
        guard case let .request(request) = HTTPRequest.parseHead(head) else {
            Issue.record("\(id): expected request")
            return
        }
        #expect(request.method == method)
        #expect(request.path == path)
        #expect(request.query == query)
        #expect(request.headers.mapValues { Array($0.unicodeScalars) } == headers.mapValues { Array($0.unicodeScalars) })
        #expect(request.body.isEmpty)
        #expect(request.contentLength == contentLength)
    }

    @Test("refused heads", arguments: [
        ("PH-X1", Data("GET / HTTP/1.1\r\nA: ".utf8) + Data([0xFF]) + Data("\r\n\r\n".utf8)),
        ("PH-X2", Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8)),
        ("PH-X3", Data("GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n".utf8)),
        ("PH-X4", Data("GET\r\n\r\n".utf8)),
        ("PH-X5", Data("GET / HTTP/1.1\r\nA: b\r\n c\r\n\r\n".utf8)),
        ("PH-X6", Data("GET / HTTP/1.1\r\nHo st: x\r\n\r\n".utf8)),
        ("PH-X7", Data("POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n".utf8)),
        ("PH-X8", Data("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\n".utf8)),
        ("PH-X9", Data("GET / HTTP/1.1\r\nHost: x\r\n".utf8)),
    ] as [(String, Data)])
    func refusedHeads(id: String, head: Data) {
        guard case .refused(status: 400) = HTTPRequest.parseHead(head) else {
            Issue.record("\(id): expected refusal with status 400")
            return
        }
    }
}
