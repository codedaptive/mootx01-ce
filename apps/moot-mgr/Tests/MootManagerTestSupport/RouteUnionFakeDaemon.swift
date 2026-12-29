// RouteUnionFakeDaemon.swift
//
// RouteUnionFakeDaemon, a loopback stand-in for the ARIA daemon; the response
// types it serves each have a file of their own beside this one. The integration target's
// EstatesRouteUnionTests.swift, LatticeRouteProxyTests.swift and ARIAProxyBodyCapTests.swift
// drive the route and raw-body vectors through it, and the validation target's
// EstatesRouteUnionTests.swift drives the R-190 deadline suite; both test targets
// reach it through `@testable import MootManagerTestSupport`.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// A loopback stand-in for the ARIA daemon. It serves one canned response per request
/// path and records each path before it writes the response, so a test can ask whether
/// the route reached the daemon at all.
///
/// Threading: the listener runs on a dedicated Thread, not the Swift cooperative pool,
/// because accept() blocks. Each accepted connection gets its own Thread, so an idle
/// client cannot stall the others. The accept loop polls with a 100 ms timeout. stop()
/// therefore needs no close(2) from another thread, which is unreliable on Darwin while
/// accept() is blocked. The listening socket is closed by the loop itself.
final class RouteUnionFakeDaemon: @unchecked Sendable {
    let port: UInt16
    let listenFD: Int32
    let routes: [String: RouteUnionDaemonResponse]
    let lock = NSLock()
    let workers = DispatchGroup()
    // Active sockets are shut down under lock; their serving threads own close().
    var connections: Set<Int32> = []
    // Both fields below are guarded by `lock`.
    var paths: [String] = []
    var lifecycle: RouteUnionLifecycle = .running

    init(routes: [String: RouteUnionDaemonResponse]) throws {
        self.routes = routes
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw RouteUnionDaemonError.socket }
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = 0 // OS-assigned
        addr.sin_addr.s_addr = inet_addr("127.0.0.1")
        let bindResult = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                bind(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard bindResult == 0, listen(fd, 16) == 0 else {
            close(fd)
            throw RouteUnionDaemonError.bind
        }
        var bound = sockaddr_in()
        var len = socklen_t(MemoryLayout<sockaddr_in>.size)
        let nameResult = withUnsafeMutablePointer(to: &bound) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                getsockname(fd, sa, &len)
            }
        }
        guard nameResult == 0 else {
            close(fd)
            throw RouteUnionDaemonError.bind
        }
        self.listenFD = fd
        self.port = UInt16(bigEndian: bound.sin_port)
    }

    /// Start the accept loop. The socket is already listening, so a connection that
    /// arrives before this call waits in the backlog.
    func start() {
        workers.enter()
        let thread = Thread {
            defer { self.workers.leave() }
            self.acceptLoop()
        }
        // stop() joins this worker from a user-initiated async test. Match that
        // priority so teardown does not wait on a lower-QoS listener.
        thread.qualityOfService = .userInitiated
        thread.start()
    }

    /// Stop accepting, interrupt active sockets, and wait for all serving threads.
    /// Paced responses observe stopping after at most their current 400 ms gap.
    func stop() {
        lock.withLock {
            lifecycle = .stopping
            for fd in connections { _ = shutdown(fd, SHUT_RDWR) }
        }
        workers.wait()
    }

    /// Request paths seen so far, in arrival order.
    var requestedPaths: [String] {
        lock.withLock { paths }
    }

    func currentLifecycle() -> RouteUnionLifecycle {
        lock.withLock { lifecycle }
    }
}
