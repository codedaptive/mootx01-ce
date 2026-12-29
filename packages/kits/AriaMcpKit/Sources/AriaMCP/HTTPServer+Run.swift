// HTTPServer+Run.swift

import LoopbackHTTP

extension HTTPServer {
    /// Bind the loopback listener and serve until the task is cancelled.
    ///
    /// The accept loop, which blocks in `poll(2)`, runs on a dedicated thread so
    /// it never occupies the cooperative pool; each accepted connection is served on its
    /// own `Task`. The accept loop uses a two-phase gate protocol so it NEVER
    /// parks inside the gate:
    ///
    ///   1. `gate.tryEnqueue()` — non-blocking depth check on the accept thread.
    ///      If the gate is at `maxConcurrent + maxQueued` depth the connection is
    ///      shed immediately with HTTP 503 + `Retry-After: 1` before returning to
    ///      the accept call.
    ///   2. `gate.waitForSlot()` — async suspension that enforces
    ///      `maxConcurrent`; runs inside the spawned Task, not on the accept thread.
    ///      The Task suspends (freeing its cooperative-executor thread) until a slot
    ///      is free, preventing the deadlock where blocked waiters starve
    ///      off-pool read continuations.
    ///
    /// This split means the accept loop is always free to accept the next fd and
    /// count or shed overflow in-line with the documented 503 behaviour. Connections
    /// that would exceed `maxConcurrent + maxQueued` never stall or hit the OS TCP
    /// backlog — they are accepted and shed promptly. Queued Tasks' async suspension
    /// ensures cooperative-executor threads remain available for off-pool read
    /// continuations, preventing that same deadlock.
    ///
    /// Cooperative shutdown: when the calling Task is cancelled, `run()` sets the
    /// stop flag and writes one byte to the accept thread's wake pipe; the thread,
    /// parked in `poll(2)` on the listen fd and the pipe, sees the flag and leaves
    /// its loop. The accept thread alone closes the listen fd, after its last use
    /// of it, so the fd number cannot be reused while the loop may still accept on
    /// it. `run()` does NOT return until the accept thread has exited and closed
    /// the fd, so any work that follows (e.g. `provider.shutdown()`) runs strictly
    /// after the last `accept()` call.
    ///
    /// - Note: For the OS-assigned `port: 0` test path, call `bind()` directly;
    ///   `bind()` returns the bound (assigned) port. `run()` has no return
    ///   value.
    /// - Throws: `SocketError` if the loopback socket cannot be bound (e.g.
    ///   `EADDRINUSE` when the port is already taken).
    public func run() async throws {
        try await serveAcceptLoop(listenFD: bind().fd)
    }

    /// Enter the accept loop on an ALREADY-BOUND file descriptor.
    ///
    /// Used by `CommunityResidentMain`: it calls `bind()` on a minimal
    /// HTTPServer BEFORE `DaemonProvider.activate()` to reserve the port early, then
    /// constructs the real dispatcher (with live estate/instance UUIDs from the
    /// activation result) and calls `serve(withFD:)` on the real server. This avoids
    /// a TOCTOU gap between descriptor publication and the server accepting connections.
    ///
    /// The fd must already be listening (`listen(2)` has been called). Cooperative
    /// shutdown works as in `run()`: cancelling the calling Task sets the stop flag
    /// and wakes the accept thread through its wake pipe, the accept thread closes
    /// the fd after its last use of it, and `serve(withFD:)` does NOT return until
    /// the accept thread has exited and closed the fd. Any code that follows (e.g.
    /// `provider.shutdown()`) therefore runs strictly after the last `accept()` call.
    ///
    /// - Parameter fd: A loopback TCP file descriptor already in the LISTEN state.
    ///   Ownership is transferred to `serve(withFD:)` — the caller must NOT close
    ///   it; `serve(withFD:)` closes it during shutdown.
    public func serve(withFD fd: Int32) async {
        await serveAcceptLoop(listenFD: fd)
    }

    /// Bind the loopback listener without entering the accept loop. Used by tests
    /// (port 0) to drive a single connection deterministically; production uses
    /// `run()`.
    public func bind() throws -> (fd: Int32, port: UInt16) {
        let (fd, boundPort) = try POSIXSocket.listenLoopbackTCP(port: port)
        Logging.stderr.log("ARIA_MCP HTTP listening on 127.0.0.1:\(boundPort) (max body \(maxBodyBytes) bytes)")
        return (fd, boundPort)
    }
}
