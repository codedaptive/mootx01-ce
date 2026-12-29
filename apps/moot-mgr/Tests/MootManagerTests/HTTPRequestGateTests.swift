// HTTPRequestGateTests.swift
//
// The predicates behind the request gate in contract loopback-consumers
// (docs/reference/LOOPBACKHTTP_SPEC.md §6 and §7), checked with no socket: the
// Origin predicate's refusals, the contract's loopback-host table, and the header
// whitespace both predicates trim (SP and HTAB only, S-672). The suffix after a
// loopback name must be empty or `:` followed by one or more ASCII digits.
//
// The end-to-end vectors T1 to T14, which send raw requests to a started host's
// listener, are in the integration target's HTTPRequestGateTests.swift.

import Testing
@testable import MootManager

// MARK: - Origin predicate (the suite the end-to-end vectors T1-T14 share)

@Suite("HTTP request gate — loopback consumers (contract T1-T14)")
struct HTTPRequestGateTests {

    @Test("Origin predicate refuses null, localhost.evil, and a loopback origin with a path",
          arguments: ["null", "http://localhost.evil", "http://127.0.0.1/path"])
    func originPredicateRefusals(origin: String) {
        #expect(!HTTPReadAPI.isOriginAllowed(origin), "origin \(origin) must be refused")
    }
}

// MARK: - Loopback host predicate table (contract loopback-consumers)

/// One row of the loopback-host table: the Host header value (nil = absent) and
/// whether `HTTPReadAPI.isLoopbackHost` must allow it.
private struct LoopbackHostRow: Sendable, CustomTestStringConvertible {
    let host: String?
    let allowed: Bool

    var testDescription: String {
        let label = host.map { "\"\($0)\"" } ?? "absent"
        return "\(label) -> \(allowed ? "allowed" : "refused")"
    }
}

/// The contract's host table. The suffix after the loopback name must be empty or
/// `:` followed by one or more ASCII digits. Anything else is refused.
private let loopbackHostRows: [LoopbackHostRow] = [
    .init(host: nil, allowed: true),
    .init(host: "", allowed: true),
    .init(host: "   ", allowed: true),
    .init(host: "127.0.0.1", allowed: true),
    .init(host: "127.0.0.1:8080", allowed: true),
    .init(host: "localhost", allowed: true),
    .init(host: "LOCALHOST", allowed: true),
    .init(host: "LocalHost:9000", allowed: true),
    .init(host: "[::1]", allowed: true),
    .init(host: "[::1]:8080", allowed: true),
    .init(host: "[::1]:65535", allowed: true),
    .init(host: "evil.example.com", allowed: false),
    .init(host: "evil.example.com:80", allowed: false),
    .init(host: "192.168.1.5", allowed: false),
    .init(host: "192.168.1.5:9000", allowed: false),
    .init(host: "localhost.evil", allowed: false),
    .init(host: "127.0.0.1.evil", allowed: false),
    .init(host: "[::1]evil", allowed: false),
    .init(host: "[::1].evil.com", allowed: false),
    .init(host: "[::1]:abc", allowed: false),
    .init(host: "127.0.0.1:abc", allowed: false),
    .init(host: "localhost:", allowed: false),
    .init(host: "localhost:80x", allowed: false),
    .init(host: "::1", allowed: false),
    .init(host: "fake-localhost", allowed: false),
    .init(host: "evil.com:127:0:0:1", allowed: false),
]

@Suite("Loopback host predicate — contract table")
struct LoopbackHostPredicateTableTests {

    @Test("isLoopbackHost matches the contract table row", arguments: loopbackHostRows)
    fileprivate func loopbackHostTable(row: LoopbackHostRow) {
        #expect(HTTPReadAPI.isLoopbackHost(row.host) == row.allowed,
                "isLoopbackHost(\(String(describing: row.host))) must be \(row.allowed)")
    }
}

// MARK: - Header whitespace trim (S-672: SP and HTAB only)

/// One row of a header-whitespace table: the raw header value and whether the
/// predicate must allow it. The description escapes every non-ASCII and control
/// scalar, so a row with a newline or a Unicode space reads as written.
private struct HeaderOWSRow: Sendable, CustomTestStringConvertible {
    let value: String
    let allowed: Bool

    var testDescription: String {
        let escaped = value.unicodeScalars.map { $0.escaped(asASCII: true) }.joined()
        return "\"\(escaped)\" -> \(allowed ? "allowed" : "refused")"
    }
}

/// Origin values around a loopback origin: SP and HTAB are trimmed, so those rows
/// are allowed; any other whitespace stays in the value, so those rows are refused.
private let originOWSRows: [HeaderOWSRow] = [
    .init(value: "http://127.0.0.1:8080\n", allowed: false),
    .init(value: "\r\nhttp://localhost", allowed: false),
    .init(value: "\u{00A0}http://localhost:9000", allowed: false),
    .init(value: "http://[::1]\u{2028}", allowed: false),
    .init(value: "\u{3000}http://127.0.0.1", allowed: false),
    .init(value: "\n", allowed: false),
    .init(value: " http://localhost:9000\t", allowed: true),
    .init(value: "\thttp://127.0.0.1 ", allowed: true),
    .init(value: " \t ", allowed: true),
]

/// Host values around a loopback name, by the same trim rule as Origin.
private let hostOWSRows: [HeaderOWSRow] = [
    .init(value: "localhost\n", allowed: false),
    .init(value: "\u{00A0}127.0.0.1", allowed: false),
    .init(value: "[::1]\u{3000}", allowed: false),
    .init(value: "\r", allowed: false),
    .init(value: "\tlocalhost:9000 ", allowed: true),
    .init(value: " 127.0.0.1\t", allowed: true),
]

@Suite("Header whitespace — SP and HTAB only (S-672)")
struct HeaderOWSTrimTests {

    @Test("isOriginAllowed trims only SP and HTAB", arguments: originOWSRows)
    fileprivate func originPredicateTrimsOnlySPAndHTAB(row: HeaderOWSRow) {
        #expect(HTTPReadAPI.isOriginAllowed(row.value) == row.allowed,
                "isOriginAllowed(\(row.testDescription))")
    }

    @Test("isLoopbackHost trims only SP and HTAB", arguments: hostOWSRows)
    fileprivate func loopbackHostTrimsOnlySPAndHTAB(row: HeaderOWSRow) {
        #expect(HTTPReadAPI.isLoopbackHost(row.value) == row.allowed,
                "isLoopbackHost(\(row.testDescription))")
    }
}
