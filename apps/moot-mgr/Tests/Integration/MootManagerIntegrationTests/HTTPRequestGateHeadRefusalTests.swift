// HTTPRequestGateHeadRefusalTests.swift
//
// Raw-wire refusal of malformed request heads and non-ASCII header names.

import Foundation
import Testing
@testable import MootManager

@Suite("HTTP request gate — request head refusal")
struct HTTPRequestGateHeadRefusalTests {
    /// Twins: Rust `malformed_header_lines_are_refused` and LoopbackHTTP
    /// `RequestParseTests.malformedHeaderLinesAreRefused`.
    @Test(arguments: [
        ("(a) SP", "GET / HTTP/1.1\r\nHost :x\r\n\r\n"),
        ("(a) HTAB", "GET / HTTP/1.1\r\nHost\t:x\r\n\r\n"),
        ("(a) SP HTAB", "GET / HTTP/1.1\r\nHost \t:x\r\n\r\n"),
        ("(b) empty name", "GET / HTTP/1.1\r\n:x\r\n\r\n"),
        ("(c) leading SP", "GET / HTTP/1.1\r\n Host: x\r\n\r\n"),
        ("(c) leading HTAB", "GET / HTTP/1.1\r\n\tHost: x\r\n\r\n"),
        ("(c) continuation", "GET / HTTP/1.1\r\nHost: a\r\n b\r\n\r\n"),
    ])
    func malformedHeaderLinesAreRefused(id: String, raw: String) async throws {
        try await assertHeadGetsNoReply(id: id, raw: raw)
    }

    /// Twins: Rust `bare_cr_or_lf_in_head_is_refused` and LoopbackHTTP
    /// `RequestParseTests.bareCRorLFInHeadIsRefused`.
    @Test(arguments: [
        ("VLF-1", "GET / HTTP/1.1\r\nX: a\nHost: evil\r\n\r\n"),
        ("VCR-1", "GET / HTTP/1.1\r\nX: a\rHost: evil\r\n\r\n"),
        ("VLF-2", "GET / HTTP/1.1\nHost: x\r\n\r\n"),
        ("VCR-2", "GET /\r HTTP/1.1\r\n\r\n"),
        ("VLF-3", "GET / HTTP/1.1\r\nX: a\n\r\n\r\n"),
        ("VCR-3", "GET / HTTP/1.1\r\nX: a\r\r\n\r\n"),
        ("moot-mgr Origin bare LF", "GET /api/server HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\n\r\n\r\n"),
    ])
    func bareCRorLFInHeadIsRefused(id: String, raw: String) async throws {
        try await assertHeadGetsNoReply(id: id, raw: raw)
    }

    /// Twin of Rust `non_ascii_field_names_get_no_reply`, using the inputs of
    /// LoopbackHTTP `HTTPRequestFieldNameTokenTests.invalidFieldNamesAreRefused` (rows V18-1..3).
    @Test(arguments: [
        ("V18-1", "GET / HTTP/1.1\r\n\u{212A}-Id: v\r\n\r\n"),
        ("V18-2", "GET / HTTP/1.1\r\n\u{00C9}Tag: v\r\n\r\n"),
        ("V18-3", "GET / HTTP/1.1\r\nX-\u{0130}D: v\r\n\r\n"),
    ])
    func nonASCIIFieldNamesGetNoReply(id: String, raw: String) async throws {
        try await assertHeadGetsNoReply(id: id, raw: raw)
    }
}
