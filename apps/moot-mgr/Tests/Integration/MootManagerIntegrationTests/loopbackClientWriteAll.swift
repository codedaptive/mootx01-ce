// loopbackClientWriteAll.swift
//
// The write loop of the raw-socket loopback client.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Write every byte of `bytes` to the client socket `fd`, retrying on EINTR.
/// Returns 0 on success, or the `errno` of the failing write (EPIPE when the
/// peer has closed). On Linux each write is a `send` with `MSG_NOSIGNAL`, so a
/// closed peer yields EPIPE rather than SIGPIPE; on Darwin a plain `write` is
/// safe only on a socket passed through `loopbackClientDisableSIGPIPE` first.
func loopbackClientWriteAll(_ fd: Int32, _ bytes: UnsafeRawBufferPointer) -> Int32 {
    guard var pointer = bytes.baseAddress else { return 0 }
    var remaining = bytes.count
    while remaining > 0 {
        #if canImport(Glibc)
        let written = send(fd, pointer, remaining, Int32(MSG_NOSIGNAL))
        #else
        let written = write(fd, pointer, remaining)
        #endif
        if written < 0 {
            if errno == EINTR { continue }
            return errno
        }
        // A zero-byte write of a non-empty buffer is no progress; report it as
        // an I/O error rather than spin.
        if written == 0 { return EIO }
        pointer = pointer.advanced(by: written)
        remaining -= written
    }
    return 0
}
