// NoSigPipeTests.swift
//
// SPEC §4 and §10, I-6: an fd handed back by POSIXSocket.acceptOne is protected from SIGPIPE.
// applyNoSigPipe(_:) sets SO_NOSIGPIPE; when setsockopt fails it closes the fd and returns
// false. acceptOne runs its protect step on every accepted fd and accepts again when that
// step refuses, so it never hands back a connection whose writes could raise SIGPIPE.
//
// Darwin only. On Linux applyNoSigPipe is a no-op that returns true, because sendAll
// passes MSG_NOSIGNAL there, so the whole suite is compiled out under Glibc.
//
// Tests run in parallel and fd numbers are reused, so no test inspects an fd number it has
// handed away. "The fd was closed" is observed through the other end, which the test owns:
// a pipe's write end fails with EPIPE once its read end is closed, and a UDS client reads EOF
// once the server end is closed.

#if !canImport(Glibc)

import Testing
import Foundation
import Darwin
@testable import LoopbackHTTP

/// A nonblocking UDS listener with one client already connected. An empty queue makes
/// accept fail rather than hang a test. The short /tmp path follows ListenUnixTests.
private struct ConnectedListener {
    let path: String
    let listenFD: Int32
    let client: Int32

    init() throws {
        let token = String(UUID().uuidString.lowercased().prefix(8))
        path = "/tmp/lbh-nsp-\(token).sock"
        try #require(path.utf8.count < 104, "the socket path must fit sun_path")
        listenFD = try POSIXSocket.listenUnix(path: path)
        do {
            let flags = fcntl(listenFD, F_GETFL)
            try #require(flags >= 0)
            try #require(fcntl(listenFD, F_SETFL, flags | O_NONBLOCK) == 0)
            client = try Self.connectClient(path: path)
        } catch {
            close(listenFD); unlink(path)
            throw error
        }
    }

    /// Queue another client before calling acceptOne, with bounded reads for failure cases.
    static func connectClient(path: String) throws -> Int32 {
        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        guard fd >= 0 else { throw SocketError.syscall("socket", errno) }
        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        // Copy the path into sun_path, leaving the final byte for the NUL terminator.
        let pathBytes = Array(path.utf8)
        withUnsafeMutableBytes(of: &addr.sun_path) { raw in
            for (i, byte) in pathBytes.prefix(raw.count - 1).enumerated() {
                raw[i] = byte
            }
        }
        let rc = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(fd, sa, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        guard rc == 0 else {
            let e = errno
            close(fd)
            throw SocketError.syscall("connect", e)
        }
        // A bounded wait on the client: if the server end were left open, a read fails
        // with EAGAIN after 2 s instead of hanging the suite.
        var timeout = timeval(tv_sec: 2, tv_usec: 0)
        let timeoutRC = setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
        guard timeoutRC == 0 else {
            let e = errno
            close(fd)
            throw SocketError.syscall("setsockopt", e)
        }
        return fd
    }

    /// Closes the test-owned fds and removes the socket file. Never the accepted fd.
    func tearDown() {
        close(client)
        close(listenFD)
        unlink(path)
    }
}

/// Proves applyNoSigPipe fails closed on a setsockopt error and leaves a good socket open
/// with SO_NOSIGPIPE set, and that acceptOne applies it and honours a refusal (I-6).
@Suite("I-6 POSIXSocket.applyNoSigPipe and acceptOne fail closed")
struct NoSigPipeTests {

    @Test("sendAll on an accepted connection returns false after its peer closes")
    func acceptedSendAllFailsWithoutSigpipe() throws {
        let conn = try ConnectedListener()
        defer { conn.tearDown() }
        let first = try #require(POSIXSocket.acceptOne(conn.listenFD))
        defer { close(first) }
        let client = try ConnectedListener.connectClient(path: conn.path)
        var clientIsOpen = true
        defer { if clientIsOpen { close(client) } }
        let accepted = try #require(POSIXSocket.acceptOne(conn.listenFD))
        defer { close(accepted) }
        var value: Int32 = 0
        var length = socklen_t(MemoryLayout<Int32>.size)
        let rc = getsockopt(accepted, SOL_SOCKET, SO_NOSIGPIPE, &value, &length)
        try #require(rc == 0)
        try #require(value != 0, "acceptOne must protect the fd before writing to a closed peer")
        close(client)
        clientIsOpen = false
        #expect(POSIXSocket.recv(accepted, max: 1) == Data())
        #expect(POSIXSocket.sendAll(accepted, Data("x".utf8)) == false)
    }

    @Test("SSE writes on an accepted connection return false after its peer closes")
    func acceptedSSEWritesFailWithoutSigpipe() throws {
        let conn = try ConnectedListener()
        defer { conn.tearDown() }
        let first = try #require(POSIXSocket.acceptOne(conn.listenFD))
        defer { close(first) }
        let client = try ConnectedListener.connectClient(path: conn.path)
        var clientIsOpen = true
        defer { if clientIsOpen { close(client) } }
        let accepted = try #require(POSIXSocket.acceptOne(conn.listenFD))
        defer { close(accepted) }
        var value: Int32 = 0
        var length = socklen_t(MemoryLayout<Int32>.size)
        let rc = getsockopt(accepted, SOL_SOCKET, SO_NOSIGPIPE, &value, &length)
        try #require(rc == 0)
        try #require(value != 0, "acceptOne must protect the fd before writing to a closed peer")
        close(client)
        clientIsOpen = false
        #expect(POSIXSocket.recv(accepted, max: 1) == Data())
        let stream = SSEStream(fd: accepted)
        #expect(stream.writeHead() == false)
        #expect(stream.send("x") == false)
        #expect(stream.sendComment("x") == false)
    }

    /// Failure path: a pipe is not a socket, so setsockopt fails with ENOTSOCK. The call must
    /// return false and must have closed the read end. Seen from the write end, which this
    /// test owns: with no reader left, a write fails with EPIPE.
    @Test("I-6 applyNoSigPipe on a non-socket returns false and closes the fd")
    func failureClosesFd() {
        var fds: [Int32] = [0, 0]
        let rc = pipe(&fds)
        precondition(rc == 0, "pipe failed: \(errno)")
        let readEnd = fds[0]
        let writeEnd = fds[1]
        defer { close(writeEnd) }
        // The write below targets a pipe with no reader. F_SETNOSIGPIPE turns the SIGPIPE
        // that would kill the test process into an EPIPE return.
        #expect(fcntl(writeEnd, F_SETNOSIGPIPE, 1) == 0)

        // applyNoSigPipe owns readEnd from here; this test never touches that number again.
        #expect(POSIXSocket.applyNoSigPipe(readEnd) == false)

        var byte: UInt8 = 0x2A
        let written = write(writeEnd, &byte, 1)
        let writeErrno = errno
        #expect(written == -1, "a write succeeded, so the read end is still open")
        #expect(writeErrno == EPIPE)
    }

    /// Success path: on a real socket the call returns true, SO_NOSIGPIPE reads back
    /// non-zero, and the fd stays open for the caller.
    @Test("I-6 applyNoSigPipe on a socket returns true, sets SO_NOSIGPIPE, keeps the fd open")
    func successSetsOptionAndKeepsFd() {
        let pair = SocketPair()
        defer { close(pair.b) }

        let kept = POSIXSocket.applyNoSigPipe(pair.a)
        #expect(kept == true)
        // On false the helper has already closed pair.a; closing it again could close a
        // number another parallel test now owns.
        guard kept else { return }
        defer { close(pair.a) }

        var value: Int32 = 0
        var len = socklen_t(MemoryLayout<Int32>.size)
        let rc = getsockopt(pair.a, SOL_SOCKET, SO_NOSIGPIPE, &value, &len)
        #expect(rc == 0)
        #expect(value != 0)

        #expect(fcntl(pair.a, F_GETFD) != -1)
    }

    /// Shipping path: the public acceptOne protects what it returns. A real UDS accept, then
    /// SO_NOSIGPIPE read back from the accepted fd.
    @Test("I-6 acceptOne returns an fd with SO_NOSIGPIPE set")
    func publicAcceptOneSetsNoSigPipe() throws {
        let conn = try ConnectedListener()
        defer { conn.tearDown() }

        let accepted = try #require(POSIXSocket.acceptOne(conn.listenFD))
        defer { close(accepted) }

        var value: Int32 = 0
        var len = socklen_t(MemoryLayout<Int32>.size)
        #expect(getsockopt(accepted, SOL_SOCKET, SO_NOSIGPIPE, &value, &len) == 0)
        #expect(value != 0, "acceptOne returned an fd without SO_NOSIGPIPE")
    }

    /// After refusal, the empty nonblocking queue makes the next accept fail. Only that
    /// syscall failure returns nil; the refused client's EOF proves its server end closed.
    @Test("I-6 acceptOne returns nil on accept failure after a refusal closes the server end")
    func refusedAcceptRetriesUntilAcceptFailureAndClosesServerEnd() throws {
        let conn = try ConnectedListener()
        defer { conn.tearDown() }

        var protectCalls = 0
        let result = POSIXSocket.acceptOne(conn.listenFD, protect: { fd in
            protectCalls += 1
            close(fd)
            // Clear errno so only the next accept can supply the expected failure.
            errno = 0
            return false
        })
        let acceptErrno = errno
        // A non-nil result names an fd the stub already closed; it is never closed again here.
        #expect(result == nil, "acceptOne handed back an fd that protect refused")
        #expect(protectCalls == 1)
        #expect(acceptErrno == EAGAIN || acceptErrno == EWOULDBLOCK,
                "nil must follow an actual accept failure on the empty queue")

        var byte: UInt8 = 0
        let n = read(conn.client, &byte, 1)
        #expect(n == 0, "the client must read EOF: the refused server end is closed")
    }

    /// Queue both peers synchronously: refuse the first and return the protected second
    /// from the same call. Peer observations remain valid even if fd numbers are reused.
    @Test("I-6 acceptOne retries a refusal and returns the next protected connection")
    func refusedAcceptReturnsNextProtectedConnection() throws {
        let conn = try ConnectedListener()
        defer { conn.tearDown() }
        let nextClient = try ConnectedListener.connectClient(path: conn.path)
        defer { close(nextClient) }

        var protectCalls = 0
        let result = POSIXSocket.acceptOne(conn.listenFD, protect: { fd in
            protectCalls += 1
            if protectCalls == 1 {
                close(fd)
                return false
            }
            return POSIXSocket.applyNoSigPipe(fd)
        })

        var byte: UInt8 = 0
        #expect(read(conn.client, &byte, 1) == 0, "the refused peer must observe EOF")
        try #require(protectCalls == 2, "one acceptOne call must protect the next queued connection")
        let accepted = try #require(result, "a refusal must not return nil while another connection is queued")
        defer { close(accepted) }

        var value: Int32 = 0
        var len = socklen_t(MemoryLayout<Int32>.size)
        #expect(getsockopt(accepted, SOL_SOCKET, SO_NOSIGPIPE, &value, &len) == 0)
        #expect(value != 0, "the next connection must be protected")
        #expect(POSIXSocket.sendAll(accepted, Data([0x2A])))
        #expect(read(nextClient, &byte, 1) == 1, "the returned connection must reach the second peer")
        #expect(byte == 0x2A)
    }
}

#endif
