// LANWakePipe.swift
// The pipe stop() writes to so the LAN accept loop leaves poll().

import MootDaemonProvider
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// The pipe `stop()` writes to so its accept loop leaves `poll()`.
///
/// The actor owns both ends: `stop()` writes one byte and closes both ends once
/// the loop has exited. The loop only polls `readFD` and never closes it, so
/// the pipe always has a reader when `stop()` writes.
struct LANWakePipe: Sendable {
    let readFD: Int32
    let writeFD: Int32

    /// Opens the pipe with a non-blocking write end, or returns nil when `pipe`
    /// or `fcntl` fails.
    static func open() -> LANWakePipe? {
        var ends: [Int32] = [-1, -1]
        guard pipe(&ends) == 0 else { return nil }
        let wakePipe = LANWakePipe(readFD: ends[0], writeFD: ends[1])
        guard setNonBlocking(wakePipe.writeFD, true) else {
            wakePipe.closeBothEnds()
            return nil
        }
        return wakePipe
    }

    /// Makes `readFD` readable. The write end is non-blocking, so the calling
    /// actor never waits on the pipe.
    func wake() {
        var byte: UInt8 = 0
        _ = write(writeFD, &byte, 1)
    }

    /// Closes both ends. Called only after the loop that polls `readFD` has exited.
    func closeBothEnds() {
        close(readFD)
        close(writeFD)
    }
}
