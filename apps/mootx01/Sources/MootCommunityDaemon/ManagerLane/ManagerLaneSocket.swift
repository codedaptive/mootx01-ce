import LoopbackHTTP
import MootDaemonProvider
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

enum ManagerLaneSocket {
    /// How long the loop waits after an accept error that persists (EMFILE, ENFILE and
    /// the like) before it accepts again.
    static let acceptBackoffMilliseconds: Int32 = 100

    /// Waits in poll() for a connection or the wake pipe, accepts and hands each
    /// connection to `accepted` with blocking I/O restored, until the stop flag is
    /// raised, the wake pipe becomes readable, or the listener fails. The caller closes
    /// the listener. Returns true only when the listener failed.
    ///
    /// An accept that fails with EAGAIN, EWOULDBLOCK, EINTR or ECONNABORTED goes round
    /// at once: no connection was waiting. Any other accept error backs off for
    /// `acceptBackoffMilliseconds`, waiting on the wake pipe alone, instead of
    /// exiting: such errors (descriptor exhaustion above all) usually clear, and the
    /// listener itself is still good.
    ///
    /// POLLERR or POLLNVAL on the listener ends the loop instead: the descriptor itself
    /// is broken or gone, so every later poll would report the same, and retrying would
    /// only keep a port file naming a listener that never answers. The caller removes
    /// the port file, and the next `start()` binds a new listener.
    static func acceptLoop(
        listenFD: Int32, wakeFD: Int32, flags: ManagerLaneLoopFlags, accepted: (Int32) -> Void
    ) -> Bool {
        var polled = [
            pollfd(fd: listenFD, events: Int16(POLLIN), revents: 0),
            pollfd(fd: wakeFD, events: Int16(POLLIN), revents: 0),
        ]
        while !flags.stopRaised.load(ordering: .acquiring) {
            // A failed poll (EINTR included) goes round again.
            guard poll(&polled, nfds_t(polled.count), -1) > 0 else { continue }
            guard polled[1].revents == 0 else { return false }
            guard polled[0].revents & Int16(POLLERR | POLLNVAL) == 0 else { return true }
            guard let fd = POSIXSocket.acceptOne(listenFD) else {
                if [EAGAIN, EWOULDBLOCK, EINTR, ECONNABORTED].contains(errno) { continue }
                guard backOff(wakeFD: wakeFD) else { return false }
                continue
            }
            // Darwin's accept() gives the connection the listener's O_NONBLOCK.
            guard setNonBlocking(fd, false) else {
                close(fd)
                continue
            }
            accepted(fd)
        }
        return false
    }

    /// Waits up to `acceptBackoffMilliseconds` on the wake pipe; false when it woke.
    private static func backOff(wakeFD: Int32) -> Bool {
        var wake = pollfd(fd: wakeFD, events: Int16(POLLIN), revents: 0)
        _ = poll(&wake, 1, acceptBackoffMilliseconds)
        return wake.revents == 0
    }
}
