// loopbackClientDisableSIGPIPE.swift
//
// Per-socket SIGPIPE protection for the raw-socket loopback client.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Stop a write on this client socket from raising SIGPIPE. Returns false when
/// the socket option could not be set.
///
/// The server sheds a connection beyond its cap (503, then close) and may do so
/// before the client has written its request. A write into a socket whose peer
/// has closed raises SIGPIPE, whose default action terminates the whole test
/// process. On Darwin, SO_NOSIGPIPE on the socket makes that write fail with
/// EPIPE instead. Linux has no such socket option; there the protection is
/// `MSG_NOSIGNAL` on every send in `loopbackClientWriteAll`, so this is a no-op.
/// The suites set it per socket rather than ignoring SIGPIPE process-wide.
func loopbackClientDisableSIGPIPE(_ fd: Int32) -> Bool {
    #if canImport(Glibc)
    return true
    #else
    var noSigPipe: Int32 = 1
    return setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size)) == 0
    #endif
}
