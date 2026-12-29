// ContentLengthTests.swift
// Content-Length accepts ASCII digits after trimming HTTP optional whitespace.

import Testing
@testable import LoopbackHTTP

@Suite("Content-Length parsing")
struct ContentLengthTests {
    @Test("parse Content-Length", arguments: [
        ("CL-1", "0", .length(0)),
        ("CL-2", "5", .length(5)),
        ("CL-3", "007", .length(7)),
        ("CL-4", "010", .length(10)),
        ("CL-5", "9223372036854775807", .length(Int.max)),
        ("CL-6", "", .invalid),
        ("CL-7", "-1", .invalid),
        ("CL-8", "+5", .invalid),
        ("CL-9", "abc", .invalid),
        ("CL-10", "5 5", .invalid),
        // SP is HTTP optional whitespace and is trimmed before parsing.
        ("CL-11", " 5", .length(5)),
        ("CL-12", "5\u{00A0}", .invalid),
        ("CL-13", "\u{0665}", .invalid),
        ("CL-14", "9223372036854775808", .invalid),
        ("CL-15", "99999999999999999999", .invalid),
        ("CL-16", "5\t", .length(5)),
        ("CL-17", "\t 12 \t", .length(12)),
        ("CL-18", "\u{00A0}5", .invalid),
        ("CL-19", "\u{3000}5", .invalid),
        ("CL-20", "5\u{3000}", .invalid),
        ("CL-21", "   ", .invalid),
        ("CL-22", "5\n", .invalid),
        ("CL-23", nil, .absent),
    ] as [(String, String?, ContentLength)])
    func parse(id: String, value: String?, expected: ContentLength) {
        #expect(ContentLength.parse(value) == expected, "\(id)")
    }
}
