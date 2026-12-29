// LoopbackHTTPTests.swift
//
// Shared socket fixtures and suite for tests of LoopbackHTTP's wire contract.
// The tests exercise request parsing, buffered-response framing, and SSE framing
// over connected socketpairs; moot-mgr's suite covers the end-to-end server.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

struct SocketPair {
    let a: Int32  // write test bytes here
    let b: Int32  // the code-under-test reads/writes here

    init() {
        var fds: [Int32] = [0, 0]
        let rc = socketpair(AF_UNIX, SOCK_STREAM, 0, &fds)
        precondition(rc == 0, "socketpair failed: \(errno)")
        a = fds[0]
        b = fds[1]
    }

    // No closeAll(): every test here closes `a` itself to signal EOF, so a
    // helper that closes BOTH invites a double close. An fd closed twice frees
    // its number for reuse, and a parallel test's socketpair() can be handed
    // that same number in between — the second close then lands on the OTHER
    // test's socket, which reads EOF with no data (empty wire) or takes SIGPIPE
    // on its next write. Close `a` explicitly, defer `close(b)`.
}

/// Drain a fd to EOF into a String (UTF-8). The peer must be closed for EOF.
func readAllUTF8(_ fd: Int32) -> String {
    var out = Data()
    while let chunk = POSIXSocket.recv(fd, max: 4096), !chunk.isEmpty {
        out.append(chunk)
    }
    return String(data: out, encoding: .utf8) ?? ""
}

/// Reads a request outcome from raw bytes sent over a socketpair.
func readOutcome(_ raw: Data, maxHeaderBytes: Int = 64 * 1024) throws -> HTTPReadOutcome {
    let pair = SocketPair()
    defer { close(pair.a); close(pair.b) }
    if !raw.isEmpty { try #require(POSIXSocket.sendAll(pair.a, raw)) }
    try #require(shutdown(pair.a, SHUT_WR) == 0)
    return HTTPRequest.readOutcome(fd: pair.b, maxHeaderBytes: maxHeaderBytes)
}

/// Returns a label for the request read outcome.
func outcomeLabel(_ outcome: HTTPReadOutcome) -> String {
    switch outcome {
    case .request: return "request"
    case .refused(let status): return "refused(\(status))"
    case .closed: return "closed"
    }
}

/// A head whose header value holds the byte 0xFF, which is not UTF-8.
let invalidUTF8Head = Data("GET / HTTP/1.1\r\nX: ".utf8) + Data([0xFF]) + Data("\r\n\r\n".utf8)

// Its tests live in HTTPRequest+ReadTests.swift, HTTPResponse+SendTests.swift, HTTPResponseTests.swift and SSEStreamTests.swift.
@Suite("LoopbackHTTP wire contract")
struct LoopbackHTTPTests {}
