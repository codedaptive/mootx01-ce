// CommunityLANTests+StopStart.swift
//
// lan_stop closes the socket, a restart does not restore serving, and stop() returns promptly (CORE-08).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Attempt a TCP connection to host:port (synchronous, 1-second timeout).
/// Returns true if the OS accepted the connection.
private func canConnect(host: String, port: Int) -> Bool {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { return false }
    defer { close(fd) }

    var tv = timeval(tv_sec: 1, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
    setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = UInt16(port).bigEndian
    inet_pton(AF_INET, host, &addr.sin_addr)

    let result = withUnsafePointer(to: &addr) { p in
        p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
            connect(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    return result == 0
}

/// Spin-wait up to `timeout` seconds for `condition` to become true.
/// Uses usleep (C function, not Thread.sleep) so it is callable from non-async contexts.
private func waitFor(timeout: TimeInterval = 2.0, _ condition: () -> Bool) -> Bool {
    let deadline = Date().addingTimeInterval(timeout)
    while Date() < deadline {
        if condition() { return true }
        usleep(50_000) // 50 ms between polls
    }
    return condition()
}

extension CommunityLANTests {

    @Test("E8-T16: lan_stop closes the socket (connection attempt fails after stop)")
    func stopClosesSocket() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let parsedURL = URL(string: endpoint),
                  let port = parsedURL.port else {
                Issue.record("start failed: \(startResult)"); return
            }

            try await awaitAccepting(accepting.stream)

            // Before stop: connection should succeed.
            #expect(canConnect(host: "127.0.0.1", port: port),
                    "connection should succeed before stop")

            let stopResult = await coord.stop()
            #expect(discriminator(stopResult) == "stopped",
                    "stop should return stopped, got \(stopResult)")

            // After stop: connection must fail.
            let canStillConnect = waitFor(timeout: 1.5) { !canConnect(host: "127.0.0.1", port: port) }
            #expect(canStillConnect, "connection should fail after stop (port \(port) should be closed)")

            let statusResult = await coord.status()
            #expect(discriminator(statusResult) == "stopped",
                    "status should be stopped after stop, got \(statusResult)")
        }
    }

    @Test("E8-T17: restart (new coordinator instance, same layout) does NOT restore serving")
    func restartDoesNotRestoreServing() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        // First coordinator: start to prove it works, then stop.
        let coord1 = scratch.makeCoordinator()
        let start1 = await coord1.start()
        #expect(discriminator(start1) == "started")
        _ = await coord1.stop()

        // Second coordinator: new instance, same layout directory.
        // Frozen-policy invariant: serving state is NEVER stored to disk,
        // so every new instance starts stopped.
        let coord2 = scratch.makeCoordinator()
        let status2 = await coord2.status()
        #expect(discriminator(status2) == "stopped",
                "new coordinator instance should start stopped (frozen policy), got \(status2)")
    }

    // MARK: Stop returns after accept loop exits
    //
    // stop returns only after the accept loop has exited. This test measures that stop
    // itself returns (does not hang) when there is no in-flight connection: the byte stop
    // writes to the wake pipe ends the loop's poll(), and the accept thread's exit latch
    // fires promptly.

    @Test("F7-T2: stop() returns promptly (loop exits on cancellation within deadline)")
    func stopReturnsPromptly() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()
            guard discriminator(startResult) == "started" else {
                Issue.record("start failed: \(startResult)"); return
            }

            try await awaitAccepting(accepting.stream)

            // Measure stop duration. The wake byte must end the loop's poll() and the
            // loop exit within the 2-second deadline.
            let before = Date()
            let stopResult = await coord.stop()
            let elapsed = Date().timeIntervalSince(before)

            #expect(discriminator(stopResult) == "stopped",
                    "stop must return stopped, got \(stopResult)")
            #expect(elapsed < 2.0,
                    "stop() must return within 2 s (the wake byte ends the accept loop); took \(elapsed) s")
        }
    }
}
