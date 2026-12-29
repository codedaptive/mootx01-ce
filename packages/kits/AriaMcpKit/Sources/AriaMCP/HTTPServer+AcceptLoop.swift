// HTTPServer+AcceptLoop.swift

import Foundation
import LoopbackHTTP
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    /// The accept thread's loop: waits in `poll(2)` until the listen fd is
    /// readable or the wake pipe is written, accepts one connection and hands
    /// it to `accepted` with blocking I/O restored, until `stopFlag` is set.
    /// `wakeFD` is the wake pipe's read end, or -1 when there is no pipe; `poll`
    /// ignores a negative fd, and the 100 ms timeout then bounds how long the
    /// loop takes to see the stop flag. When `listenNonBlocking` is false the
    /// loop never calls `accept()`: the listen fd is left out of the poll set
    /// and the loop only waits for the stop flag.
    static func acceptLoop(
        listenFD: Int32,
        listenNonBlocking: Bool,
        wakeFD: Int32,
        stopFlag: borrowing Atomic<Bool>,
        probe: AcceptLoopProbe?,
        accepted: (Int32) -> Void
    ) {
        var fds = [
            pollfd(fd: listenNonBlocking ? listenFD : -1, events: Int16(POLLIN), revents: 0),
            pollfd(fd: wakeFD, events: Int16(POLLIN), revents: 0),
        ]
        let timeout: Int32 = wakeFD < 0 ? 100 : -1
        while true {
            probe?.beforeAccept(listenFD)
            if stopFlag.load(ordering: .acquiring) { break }
            // A failed poll (EINTR included) or a timeout goes back to the top.
            let ready = poll(&fds, nfds_t(fds.count), timeout)
            if stopFlag.load(ordering: .acquiring) { break }
            // nil means the accept syscall failed; a connection whose socket
            // protection fails is closed and retried inside LoopbackHTTP. The listen
            // fd is non-blocking, so that retry cannot block, and nil (EAGAIN,
            // ECONNABORTED, …) means no connection came out of this accept: the next iteration polls again.
            guard listenNonBlocking, ready > 0, let cfd = POSIXSocket.acceptOne(listenFD) else { continue }
            // Darwin's accept(2) gives the connection the listener's O_NONBLOCK;
            // the per-connection reads and writes expect a blocking fd.
            guard setNonBlocking(cfd, false) else {
                close(cfd)
                continue
            }
            accepted(cfd)
        }
    }

    /// Creates the accept loop's wake pipe: both ends close-on-exec, the write
    /// end non-blocking. Returns nil when `pipe(2)` fails.
    static func makeWakePipe() -> (read: Int32, write: Int32)? {
        var ends: [Int32] = [-1, -1]
        guard pipe(&ends) == 0 else { return nil }
        for end in ends { _ = fcntl(end, F_SETFD, FD_CLOEXEC) }
        setNonBlocking(ends[1], true)
        return (ends[0], ends[1])
    }

    /// Sets or clears `O_NONBLOCK` on `fd`; false when `fcntl` fails.
    @discardableResult
    static func setNonBlocking(_ fd: Int32, _ on: Bool) -> Bool {
        let flags = fcntl(fd, F_GETFL)
        guard flags >= 0 else { return false }
        return fcntl(fd, F_SETFL, on ? flags | O_NONBLOCK : flags & ~O_NONBLOCK) == 0
    }
}
