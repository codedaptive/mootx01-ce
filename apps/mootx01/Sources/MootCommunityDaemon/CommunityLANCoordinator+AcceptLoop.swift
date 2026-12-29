// CommunityLANCoordinator+AcceptLoop.swift
//
// The LAN accept loop that runs on the coordinator's dedicated accept thread,
// hands each admitted connection to a thread of its own, and blocks in poll()
// between connections.

import Foundation
import LoopbackHTTP
import MootDaemonProvider
import MootProductIdentity
import OSLog
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.LAN")

extension CommunityLANCoordinator {

    // MARK: - Accept loop (static, off-actor)

    /// The TCP accept loop. Runs on the dedicated Thread that start() creates, so
    /// its blocking poll() never occupies a cooperative executor thread. It reads
    /// no client; past `maximumConnections` it writes the 503 busy answer through
    /// `refuseBusy` (a send of at most 1 second) and closes. Each admitted connection
    /// is served on a thread of its own, so a client that stops sending or reading
    /// holds up only itself.
    ///
    /// Each iteration checks `stopFlag`, announces the accept attempt to the test
    /// seam, then blocks in poll() on the listener and the wake pipe's read end.
    /// The loop exits when the flag is raised, when the pipe is readable or reports
    /// an error, when the listener reports POLLERR or POLLNVAL, or when accept()
    /// fails with anything but EAGAIN, EWOULDBLOCK, EINTR or ECONNABORTED. This
    /// thread is the listener's only user, so it closes the listener on every
    /// exit, then waits for every in-flight connection; it never closes the wake
    /// pipe, which stop() owns.
    ///
    /// At most `maximumConnections` connections are served at once; one past that
    /// is answered 503 busy and closed without being read.
    ///
    /// ELIGIBILITY AT REQUEST TIME: each connection's route reads the ledger
    /// file fresh for every request. This ensures that a refresh_eligibility call (which updates
    /// the ledger on disk via the capture coordinator) takes effect immediately on
    /// subsequent LAN requests — no in-process cache invalidation is needed.
    ///
    /// Each request is authenticated and routed by
    /// `lanResponse(to:credential:ledgerURL:now:)`.
    static func runAcceptLoop(
        listenFD: Int32,
        wakeFD: Int32,
        credential: LANCredential,
        ledgerURL: URL,
        ioDeadlineSeconds: Int,
        stopFlag: LANAcceptStopFlag,
        accepting: (@Sendable () -> Void)?
    ) {
        log.debug("lan accept loop: started on fd=\(listenFD)")
        let admission = ManagerLaneAdmission(limit: maximumConnections)
        let inFlight = DispatchGroup()
        // Runs before the Thread closure's defer signals the exit latch, so the
        // listener is closed, and every in-flight connection has closed, by the time
        // stop() returns.
        defer {
            close(listenFD)
            inFlight.wait()
        }
        // The flag is checked before every accept attempt, so a stop() raised while
        // a connection is being handed off ends the loop before the next accept.
        while !stopFlag.raised.load(ordering: .acquiring) {
            accepting?()
            guard awaitConnection(listenFD: listenFD, wakeFD: wakeFD) else {
                log.debug("lan accept loop: woken to stop, or a polled fd failed — exiting")
                break
            }
            guard let clientFD = POSIXSocket.acceptOne(listenFD) else {
                let acceptError = errno
                // No connection was waiting (the poll was interrupted, or the peer reset
                // the connection before accept() took it), or accept() was interrupted:
                // go round again.
                if [EAGAIN, EWOULDBLOCK, EINTR, ECONNABORTED].contains(acceptError) { continue }
                log.debug("lan accept loop: accept failed errno=\(acceptError) — exiting")
                break
            }
            let acceptedAt = DispatchTime.now()
            // Darwin's accept() gives the client fd the listener's O_NONBLOCK;
            // serveConnection needs blocking reads and writes.
            guard setNonBlocking(clientFD, false) else {
                close(clientFD)
                continue
            }
            guard admission.admit() else {
                ManagerLaneListener.refuseBusy(clientFD)
                continue
            }
            // A connection this iteration accepted is served even if stop() raised the
            // flag meanwhile: skipping it would leave the client hanging, and the
            // deadlines bound how long it can take.
            let connection = ManagerLaneConnection(fd: clientFD, admission: admission)
            inFlight.enter()
            let server = Thread {
                defer { inFlight.leave() }
                serveConnection(connection, acceptedAt: acceptedAt, credential: credential,
                                ledgerURL: ledgerURL, ioDeadlineSeconds: ioDeadlineSeconds)
            }
            server.name = "\(MootProductIdentity.productRoot).community.lan.connection"
            server.start()
        }
        log.debug("lan accept loop: exited")
    }

    /// Blocks in poll() until the listener or the wake pipe is ready.
    ///
    /// Returns false when the loop must exit: the pipe is readable (stop() wrote
    /// to it) or reports any other event, or the listener reports POLLERR or
    /// POLLNVAL. A poll() interrupted by a signal (EINTR) reports no events, so it
    /// returns true, and the non-blocking accept() that follows returns EAGAIN when
    /// no connection is waiting.
    private static func awaitConnection(listenFD: Int32, wakeFD: Int32) -> Bool {
        var polled = [
            pollfd(fd: listenFD, events: Int16(POLLIN), revents: 0),
            pollfd(fd: wakeFD, events: Int16(POLLIN), revents: 0),
        ]
        _ = poll(&polled, nfds_t(polled.count), -1)
        return polled[1].revents == 0 && polled[0].revents & Int16(POLLERR | POLLNVAL) == 0
    }
}
