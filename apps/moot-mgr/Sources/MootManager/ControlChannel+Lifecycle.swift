// ControlChannel+Lifecycle.swift
//
// Starting and stopping the channel.

import Dispatch
import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ControlChannel {
    // MARK: - Lifecycle

    /// Create the socket (bound + chmod 0600) and begin accepting connections.
    ///
    /// - Throws: `SocketError` if the socket cannot be created/bound/chmod'd.
    public func start() throws {
        // Keep the current generation until its accept thread and requests finish.
        // In particular, actor reentrancy during stop must not restart its running flag.
        guard acceptThread == nil else { return }
        let fd = try POSIXSocket.listenUnix(path: socketPath)
        // Readiness can change before accept. Keep the listener nonblocking so
        // neither a stale readiness event nor a missing socket pathname can
        // strand stop() in a blocking accept. Keep every other descriptor flag.
        let flags = fcntl(fd, F_GETFL, 0)
        guard flags >= 0, fcntl(fd, F_SETFL, flags | O_NONBLOCK) == 0 else {
            let error = errno
            close(fd)
            unlink(socketPath)
            throw SocketError.syscall("fcntl", error)
        }
        self.listenFD = fd
        let requests = DispatchGroup()
        requestsInFlight = requests
        running.set(true)
        // The accept thread runs off the actor and cannot read the actor-isolated hook,
        // so it receives a copy captured here. A later setAcceptedConnectionHook call
        // does not reach a thread that has already started.
        let acceptedHook = acceptedConnectionHook

        let thread = Thread { [weak self, fd, running, requests, acceptedHook] in
            while running.get() {
                // The 20 ms idle poll bounds the kernel wait without relying on
                // shutdown waking a Darwin UDS listener or a pathname wakeup.
                var readiness = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
                let ready = poll(&readiness, 1, 20)
                guard running.get() else { break }
                guard ready > 0, let cfd = POSIXSocket.acceptOne(fd) else { continue }
                // Test seam: nil in production, so this costs one nil check per accepted
                // connection. Optional chaining skips building the probe when no hook is set.
                acceptedHook?({ running.get() })
                // Once accepted, finish the request even if stop races this handoff.
                guard let self else { close(cfd); break }
                // Darwin may inherit O_NONBLOCK. acceptOne does not clear it;
                // delayed requests need blocking reads with their receive deadline.
                let clientFlags = fcntl(cfd, F_GETFL, 0)
                guard clientFlags >= 0, fcntl(cfd, F_SETFL, clientFlags & ~O_NONBLOCK) == 0 else {
                    close(cfd)
                    continue
                }
                // Register synchronously on the accept thread, not inside the task:
                // stop can observe thread exit before the actor runs a queued task.
                requests.enter()
                Task {
                    defer { requests.leave() }
                    await self.serve(cfd)
                }
            }
        }
        thread.name = MootProductIdentity.Queues.managerControlChannelAccept
        thread.start()
        self.acceptThread = thread
        logger.info("ControlChannel listening on UDS \(self.socketPath) (0600)")
    }

    /// Stop accepting, remove the socket file, and await accept-thread and request
    /// completion, including reply writes and descriptor closes. Idempotent; only
    /// request reads have a deadline, not dispatch, writes, or shutdown as a whole.
    public func stop() async {
        running.set(false)
        let fd = listenFD
        listenFD = -1
        // Keep this generation's descriptor alive until accept has exited so a
        // delayed accept cannot accidentally use a recycled descriptor number.
        // Only the first concurrent stop owns this close.
        defer { if fd >= 0 { close(fd) } }
        if fd >= 0 {
            // Attempt shutdown before close. Darwin may return ENOTCONN; the
            // bounded, nonblocking accept loop still observes running without
            // needing the socket pathname to exist or name the same listener.
            _ = shutdown(fd, SHUT_RDWR)
        }
        unlink(socketPath)
        guard let thread = acceptThread else { return }
        let requests = requestsInFlight
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            DispatchQueue.global(qos: .userInitiated).async {
                // Foundation Thread has no join. Poll its actual completion off the
                // cooperative pool: a signal inside the thread's defer is too early.
                while !thread.isFinished {
                    Thread.sleep(forTimeInterval: 0.001)
                }
                continuation.resume()
            }
        }
        // Actual thread exit seals registration: no more requests can enter this
        // generation's group. notify suspends without blocking a cooperative worker,
        // and each task leaves only after serve's reply/close defer has completed.
        if let requests {
            await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
                requests.notify(queue: .global(qos: .userInitiated)) {
                    continuation.resume()
                }
            }
        }
        // Concurrent stops retain the same generation through both suspensions.
        // A later waiter must not clear a thread/group started after the first returned.
        if acceptThread === thread {
            acceptThread = nil
            requestsInFlight = nil
        }
    }
}
