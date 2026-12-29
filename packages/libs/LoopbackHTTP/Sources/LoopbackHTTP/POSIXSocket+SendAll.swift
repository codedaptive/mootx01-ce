// POSIXSocket+SendAll.swift
//
// Writing all of a buffer to a socket.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension POSIXSocket {

    /// Write all of `data` to the fd. Returns true on success. A peer-closed
    /// connection returns false (EPIPE) rather than raising SIGPIPE, but only for
    /// fds from `acceptOne`: Darwin sets SO_NOSIGPIPE there and Linux passes
    /// MSG_NOSIGNAL here. On Darwin, an fd obtained any other way can raise SIGPIPE.
    @discardableResult
    public static func sendAll(_ fd: Int32, _ data: Data) -> Bool {
        var remaining = data
        while !remaining.isEmpty {
            let written = remaining.withUnsafeBytes { ptr -> Int in
                #if canImport(Glibc)
                send(fd, ptr.baseAddress, remaining.count, Int32(MSG_NOSIGNAL))
                #else
                write(fd, ptr.baseAddress, remaining.count)
                #endif
            }
            if written <= 0 { return false }
            remaining.removeFirst(written)
        }
        return true
    }
}
