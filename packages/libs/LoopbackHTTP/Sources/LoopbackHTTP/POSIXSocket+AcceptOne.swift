// POSIXSocket+AcceptOne.swift
//
// Accepting one connection protected from SIGPIPE, and the seam tests drive.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension POSIXSocket {

    /// Accept one protected connection on a listening fd. Returns the connection fd,
    /// or nil only if the accept syscall was interrupted/failed (the caller decides
    /// whether to retry). If SO_NOSIGPIPE cannot be set, that connection is closed
    /// and acceptance continues within this call (fail closed, SPEC I-6).
    public static func acceptOne(_ listenFD: Int32) -> Int32? {
        // SIGPIPE suppression: a peer that closes its end mid-response (a
        // browser tab closing, an origin-rejected probe hanging up, a curl ^C)
        // must surface as a write error (EPIPE) handled by sendAll's
        // `written <= 0` path — NOT as a SIGPIPE that kills the whole daemon
        // process. applyNoSigPipe is the protection every shipping accept uses.
        acceptOne(listenFD, protect: applyNoSigPipe)
    }

    /// Accept one connection and run `protect` on it before handing it back.
    /// The public `acceptOne(_:)` passes `applyNoSigPipe`; tests pass a stub so
    /// the fail-closed branch can be driven on a real accepted socket.
    ///
    /// - Parameters:
    ///   - listenFD: A listening descriptor.
    ///   - protect: Called once per accepted fd. Returns true when the fd is
    ///     safe to hand to the caller and still open. On false it MUST already
    ///     have closed the fd: this function accepts again without touching
    ///     the refused fd, whose number may already have been reused.
    /// - Returns: A protected accepted fd, or nil only when the accept syscall fails.
    static func acceptOne(_ listenFD: Int32, protect: (Int32) -> Bool) -> Int32? {
        while true {
            let cfd = accept(listenFD, nil, nil)
            guard cfd >= 0 else { return nil }
            // Fail closed: protect owns the close on refusal; accept the next connection.
            guard protect(cfd) else { continue }
            return cfd
        }
    }

    /// Protect an accepted connection fd from SIGPIPE (SPEC I-6). Returns true
    /// when the fd is safe to write to and still open.
    ///
    /// Darwin has no MSG_NOSIGNAL flag for write(2), so SO_NOSIGPIPE is set on
    /// the fd itself. If setsockopt fails, the fd is closed and false is
    /// returned: the caller now owns nothing and must not use or close it.
    /// On Linux the option does not exist and sendAll passes MSG_NOSIGNAL to
    /// send(2) instead, so this returns true without touching the fd.
    static func applyNoSigPipe(_ fd: Int32) -> Bool {
        #if !canImport(Glibc)
        var one: Int32 = 1
        let rc = setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &one, socklen_t(MemoryLayout<Int32>.size))
        guard rc == 0 else {
            close(fd)
            return false
        }
        #endif
        return true
    }
}
