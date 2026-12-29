// HTTPReadAPI+Lifecycle.swift
//
// Binding the listener, the accept loop, and stopping.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Lifecycle

    /// Bind the listening socket to 127.0.0.1:port and start the accept loop.
    ///
    /// - Throws: `SocketError` if the socket cannot be created/bound.
    public func start() throws {
        let (fd, port) = try POSIXSocket.listenLoopbackTCP(port: requestedPort)
        self.listenFD = fd
        self.actualPort = port
        running.set(true)

        // The accept loop blocks on accept(); run it on a dedicated thread so it
        // never occupies the cooperative pool. Each accepted connection is handed
        // to the actor for serving, subject to the concurrency gate.
        let gate = connGate
        let thread = Thread { [weak self, fd, running, gate] in
            while running.get() {
                guard let cfd = POSIXSocket.acceptOne(fd) else {
                    if !running.get() { break }
                    continue
                }
                guard let self else { close(cfd); break }

                // Admission (accept thread, NON-BLOCKING): tryEnqueue increments
                // the active count and returns false immediately when the cap is
                // reached — it never blocks. The accept loop sheds the connection
                // inline with HTTP 503 + Retry-After and loops back to accept()
                // without parking.
                guard gate.tryEnqueue() else {
                    // Cap exceeded: write 503 and close before any request
                    // parsing runs. This keeps the shed path on the accept
                    // thread (fast, no dispatch).
                    Self.sendShedResponse(fd: cfd)
                    close(cfd)
                    continue
                }

                // The slot was reserved by tryEnqueue above and is held until the
                // release() below, so the Task has no admission step of its own.
                Task {
                    // Slot-release invariant: release MUST be called on every
                    // exit path — normal completion, host shutdown, or error.
                    defer { gate.release() }
                    await self.serve(cfd)
                }
            }
        }
        thread.name = MootProductIdentity.Queues.managerHTTPReadAPIAccept
        thread.start()
        self.acceptThread = thread
        logger.info("HTTPReadAPI listening on 127.0.0.1:\(port)")
    }

    /// Stop accepting connections, close the listener and stop the automatic lane
    /// check. Idempotent.
    public func stop() async {
        await laneKeepAlive.stop()
        running.set(false)
        if listenFD >= 0 {
            // Closing the listening fd unblocks accept() so the thread exits.
            close(listenFD)
            listenFD = -1
        }
        acceptThread = nil
    }

    /// The port the listener is bound to (resolves an OS-assigned port).
    public func boundPort() -> UInt16 {
        actualPort != 0 ? actualPort : requestedPort
    }
}
