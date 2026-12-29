// HeaderCapTests.swift
//
// Contract C1: the header-block cap in HTTPRequest.read(fd:maxHeaderBytes:maxBodyBytes:).
// The cap applies to the header block: the bytes from the start of the buffer up to
// and including the CRLFCRLF terminator. It must not be measured against the whole
// buffer, because body bytes that arrive in the same read sit past the terminator and
// are not header bytes (V1.3 pins that case).

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Builds a header block of exactly `totalBytes` bytes, CRLFCRLF terminator included.
/// The block is `requestLine`, then `extraHeaders` (each line already CRLF-terminated),
/// then an `X-Pad` header whose value is filled with "p" so the length is exact.
private func headerBlock(totalBytes: Int, requestLine: String, extraHeaders: String = "") -> String {
    let fixed = requestLine + "\r\n" + extraHeaders + "X-Pad: " + "\r\n\r\n"
    let pad = max(0, totalBytes - fixed.utf8.count)
    return requestLine + "\r\n" + extraHeaders + "X-Pad: " + String(repeating: "p", count: pad) + "\r\n\r\n"
}

@Suite("C1 header cap: maxHeaderBytes bounds the header block")
struct HeaderCapTests {

    @Test("V1.1 a header block of exactly maxHeaderBytes, terminator included, parses")
    func headerBlockAtCapParses() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = headerBlock(totalBytes: 64, requestLine: "GET /at-cap HTTP/1.1")
        #expect(raw.utf8.count == 64, "fixture must be exactly 64 bytes")
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b, maxHeaderBytes: 64)
        #expect(req != nil, "a header block equal to the cap is not over the cap")
        #expect(req?.method == "GET")
        #expect(req?.path == "/at-cap")
    }

    @Test("V1.2 a header block one byte over maxHeaderBytes, terminator present, is rejected")
    func headerBlockOverCapRejected() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let raw = headerBlock(totalBytes: 65, requestLine: "GET /over-cap HTTP/1.1")
        #expect(raw.utf8.count == 65, "fixture must be exactly 65 bytes")
        _ = POSIXSocket.sendAll(pair.a, Data(raw.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b, maxHeaderBytes: 64)
        #expect(req == nil, "a complete header block larger than maxHeaderBytes must be rejected")
    }

    @Test("V1.3 body bytes sharing the write with an at-cap header block are not header bytes")
    func bodyBytesSharingWriteDoNotCountTowardCap() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let head = headerBlock(
            totalBytes: 64,
            requestLine: "POST /body HTTP/1.1",
            extraHeaders: "Content-Length: 5\r\n"
        )
        #expect(head.utf8.count == 64, "fixture header block must be exactly 64 bytes")
        // The 5 body bytes arrive in the same write, so they land in the same read as the
        // terminator. A cap measured on the whole buffer (69 bytes) would reject this request.
        _ = POSIXSocket.sendAll(pair.a, Data((head + "hello").utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b, maxHeaderBytes: 64)
        #expect(req != nil, "body bytes after the terminator must not count toward maxHeaderBytes")
        #expect(req?.body == Data("hello".utf8))
    }

    @Test("V1.4 EOF before the terminator, under the cap, returns nil")
    func eofBeforeTerminatorUnderCapReturnsNil() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        // A partial head with no CRLFCRLF anywhere. It is under the cap, so only EOF can end the read.
        let partial = "GET /partial HTTP/1.1\r\nX-Pad: pp"
        #expect(partial.utf8.count < 64, "fixture must stay under maxHeaderBytes")
        _ = POSIXSocket.sendAll(pair.a, Data(partial.utf8))
        shutdown(pair.a, SHUT_WR)

        let req = HTTPRequest.read(fd: pair.b, maxHeaderBytes: 64)
        #expect(req == nil, "a header block cut short by EOF is not a request")
    }
}
