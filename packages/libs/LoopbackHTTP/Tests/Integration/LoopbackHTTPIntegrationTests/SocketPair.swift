// SocketPair.swift
//
// Provides a connected socketpair for the integration test of applyNoSigPipe.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

struct SocketPair {
    let a: Int32  // passed to applyNoSigPipe
    let b: Int32  // peer retained by the test

    init() {
        var fds: [Int32] = [0, 0]
        let rc = socketpair(AF_UNIX, SOCK_STREAM, 0, &fds)
        precondition(rc == 0, "socketpair failed: \(errno)")
        a = fds[0]
        b = fds[1]
    }

    // applyNoSigPipe owns `a` once called and closes it on failure. The test
    // closes `a` only after true and defers close(b). There is no closeAll():
    // closing `a` twice could close an fd reused by a parallel test in between,
    // causing unexpected EOF or SIGPIPE on that test's socket.
}
