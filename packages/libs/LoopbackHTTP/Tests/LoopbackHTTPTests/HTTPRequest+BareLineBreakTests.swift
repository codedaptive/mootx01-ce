// HTTPRequest+BareLineBreakTests.swift
// Byte-level checks on partial and complete HTTP heads.

import Foundation
import Testing
@testable import LoopbackHTTP

@Suite("HTTPRequest bareLineBreak")
struct HTTPRequestBareLineBreakTests {
    @Test("bare line breaks", arguments: [
        ("BL-1", Data("GET / HTTP/1.1\r\nHost: x".utf8), true, nil),
        ("BL-2", Data("GET / HTTP/1.1\r\nHost: x\r".utf8), true, nil),
        ("BL-3", Data("GET / HTTP/1.1\r\nHost: x\r".utf8), false, .bareCR),
        ("BL-4", Data("GET / HTTP/1.1\nHost: x".utf8), true, .bareLF),
        ("BL-5", Data("GET / HTTP/1.1\rHost: x".utf8), true, .bareCR),
        ("BL-6", Data("\nHost: x".utf8), true, .bareLF),
        ("BL-7", Data(), true, nil),
        ("BL-8", Data([0xFF, 0x0D, 0x0A]), true, nil),
        ("BL-9", Data("GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\n".utf8), true, nil),
        ("BL-10", Data("GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\n".utf8), false, nil),
        ("BL-11", Data("GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8), true, nil),
        ("BL-12", Data("GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8), false, nil),
        ("BL-13", Data("GET / HTTP/1.1\r\nHost:\u{0301}x\r\n\r\n".utf8), true, nil),
        ("BL-14", Data("GET / HTTP/1.1\r\nHost:\u{0301}x\r\n\r\n".utf8), false, nil),
        ("BL-15", Data("GET  /x  HTTP/1.1\r\n\r\n".utf8), true, nil),
        ("BL-16", Data("GET  /x  HTTP/1.1\r\n\r\n".utf8), false, nil),
        ("BL-17", Data("!GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8).dropFirst(), true, nil),
        ("BL-18", Data("!GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n".utf8).dropFirst(), false, nil),
        ("BL-19", Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8), true, .bareLF),
        ("BL-20", Data("GET / HTTP/1.1\nHost: x\r\n\r\n".utf8), false, .bareLF),
        ("BL-21", Data("GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n".utf8), true, .bareCR),
        ("BL-22", Data("GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n".utf8), false, .bareCR),
        ("BL-23", Data("!\nX".utf8).dropFirst(), true, .bareLF),
        ("BL-24", Data("\nX\rY".utf8), true, .bareLF),
        ("BL-25", Data("\rX\nY".utf8), true, .bareCR),
        ("BL-26", Data([0xE2, 0x82]), true, nil),
    ] as [(String, Data, Bool, HTTPHeadRefusal?)])
    func bareLineBreak(id: String, head: Data, partial: Bool, expected: HTTPHeadRefusal?) {
        #expect(HTTPRequest.bareLineBreak(in: head, partial: partial) == expected)
    }
}
