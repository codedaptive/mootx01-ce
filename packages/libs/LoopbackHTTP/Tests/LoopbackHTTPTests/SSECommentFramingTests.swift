// SSECommentFramingTests.swift
//
// Contract C4 (comment): SSEStream.sendComment(_:) writes an SSE comment block. The text is
// split into lines and each line becomes one ": <line>" field. A blank line then ends the
// block. The split is the same as SSEStream.send: CRLF, LF and CR are line breaks, and CRLF
// counts as ONE break. U+2028 is not a break and stays inside its line. Empty segments are
// kept, so a trailing break produces an empty comment line.
//
// A line that starts with a colon is an SSE comment. Clients ignore it as data, so a comment
// block carries no event payload.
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

@Suite("C4 SSEStream.sendComment writes a comment block")
struct SSECommentFramingTests {

    @Test(
        "C4 sendComment writes one ': ' line per segment, then a blank line",
        arguments: [
            ("ping", ": ping\n\n"),
            ("a\nb", ": a\n: b\n\n"),
            ("a\r\nb", ": a\n: b\n\n"),
            ("", ": \n\n"),
            // The three rows below are not in the contract's listed vectors. They follow from
            // the stated break rule and mirror the send vectors in SSESendFramingTests.
            ("a\rb", ": a\n: b\n\n"),
            ("a\n", ": a\n: \n\n"),
            ("a\u{2028}b", ": a\u{2028}b\n\n"),
        ]
    )
    func commentFramesLines(text: String, expected: String) {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let sse = SSEStream(fd: pair.a)
        #expect(sse.sendComment(text) == true)
        shutdown(pair.a, SHUT_WR)

        #expect(readAllUTF8(pair.b) == expected)
    }
}
