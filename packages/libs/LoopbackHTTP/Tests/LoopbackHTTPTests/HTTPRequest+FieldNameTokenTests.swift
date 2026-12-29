// HTTPRequest+FieldNameTokenTests.swift
// RFC 9110 field names contain ASCII tchar scalars only.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private func readRequest(_ raw: String) throws -> HTTPRequest? {
    let pair = SocketPair()
    defer { close(pair.a); close(pair.b) }
    try #require(POSIXSocket.sendAll(pair.a, Data(raw.utf8)))
    try #require(shutdown(pair.a, SHUT_WR) == 0)
    return HTTPRequest.read(fd: pair.b)
}

@Suite("HTTPRequest field-name tokens")
struct HTTPRequestFieldNameTokenTests {
    @Test("isFieldNameToken checks RFC 9110 tchar scalars", arguments: [
        ("TK-1", "Host", true),
        ("TK-2", "", false),
        ("TK-3", "Ho st", false),
        ("TK-4", "Ho\tst", false),
        ("TK-5", "Host\u{0301}", false),
        ("TK-6", "X-a!#$%&'*+-.^_`|~09", true),
        ("TK-7", "\u{212A}", false),
        ("TK-8", "Ho(st", false),
        ("TK-9", "X-\u{007F}", false),
    ])
    func isFieldNameToken(id: String, name: String, expected: Bool) {
        #expect(HTTPRequest.isFieldNameToken(name.unicodeScalars) == expected)
    }

    @Test("invalid field names are refused", arguments: [
        ("VTN-1", "Host \u{0301}:x"),
        ("VTN-2", "Ho st: x"),
        ("VTN-3", "Ho\tst: x"),
        ("VTN-4", "Ho\"st: x"),
        ("VTN-5", "Ho(st: x"),
        ("VTN-6", "\u{0301}Host: x"),
        ("VTN-7", "Host\u{0301}: x"),
        ("VTN-8", "X-\u{007F}: v"),
        ("V18-1", "\u{212A}-Id: v"),
        ("V18-2", "\u{00C9}Tag: v"),
        ("V18-3", "X-\u{0130}D: v"),
        ("VTN-9", "\u{00A0}X-Name\u{3000}: v"),
    ])
    func invalidFieldNamesAreRefused(id: String, line: String) throws {
        #expect(try readRequest("GET / HTTP/1.1\r\n" + line + "\r\n\r\n") == nil)
    }

    @Test("ASCII tchar field name is accepted", arguments: [
        ("VTN-10", "X-a!#$%&'*+-.^_`|~09: v"),
    ])
    func tokenFieldNameIsAccepted(id: String, line: String) throws {
        let parsed = try readRequest("GET / HTTP/1.1\r\n" + line + "\r\n\r\n")
        let request = try #require(parsed)
        #expect(request.headers.count == 1)
        let header = try #require(request.headers.first)
        #expect(Array(header.key.unicodeScalars) == Array("x-a!#$%&'*+-.^_`|~09".unicodeScalars))
        #expect(Array(header.value.unicodeScalars) == Array("v".unicodeScalars))
    }
}
