// SSESendFramingTests.swift
//
// Contract C4 (send): SSEStream.send(_:) splits a payload into lines and writes one
// "data: <line>" field per line, then a blank line that ends the event. Line breaks are
// exactly CRLF, LF or CR, and CRLF counts as ONE break. Other Unicode line separators
// (U+2028 here) stay inside the line. Empty segments are kept, so a trailing break
// produces an empty data field.
//
// The expected strings are compared exactly. The writer shuts down its side before the
// read, so readAllUTF8 always reaches EOF.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("C4 SSEStream.send splits payload lines")
struct SSESendFramingTests {

    @Test(
        "C4 send writes one data field per line; CRLF, LF and CR each end a line",
        arguments: [
            ("a", "data: a\n\n"),
            ("a\nb", "data: a\ndata: b\n\n"),
            ("a\r\nb", "data: a\ndata: b\n\n"),
            ("a\rb", "data: a\ndata: b\n\n"),
            ("a\n", "data: a\ndata: \n\n"),
            ("", "data: \n\n"),
            ("a\u{2028}b", "data: a\u{2028}b\n\n"),
        ]
    )
    func sendFramesLines(payload: String, expected: String) {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let sse = SSEStream(fd: pair.a)
        #expect(sse.send(payload) == true)
        shutdown(pair.a, SHUT_WR)

        #expect(readAllUTF8(pair.b) == expected)
    }
}
