// CommunityLANTests+ListenerFD.swift
//
// A stopped listener's fd stays open until its accept loop exits, and the loop closes it (CORE-08).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// The local port of `fd` when it is an open IPv4 TCP socket with no peer, else nil.
///
/// This does not read the listen state: Darwin's getsockopt rejects SO_ACCEPTCONN with
/// ENOPROTOOPT. The test that uses it makes no connection to the OS-assigned port it
/// checks, so there the only TCP socket bound to that port without a peer is the
/// coordinator's listener.
private func listeningPort(of fd: Int32) -> Int? {
    guard fcntl(fd, F_GETFD) != -1 else { return nil }
    var socketType: Int32 = 0
    var socketTypeLength = socklen_t(MemoryLayout<Int32>.size)
    guard getsockopt(fd, SOL_SOCKET, SO_TYPE, &socketType, &socketTypeLength) == 0,
          socketType == SOCK_STREAM else { return nil }
    var address = sockaddr_in()
    var addressLength = socklen_t(MemoryLayout<sockaddr_in>.size)
    let named = withUnsafeMutablePointer(to: &address) { p in
        p.withMemoryRebound(to: sockaddr.self, capacity: 1) { getsockname(fd, $0, &addressLength) }
    }
    guard named == 0, address.sin_family == sa_family_t(AF_INET) else { return nil }
    var peer = sockaddr_in()
    var peerLength = socklen_t(MemoryLayout<sockaddr_in>.size)
    let peered = withUnsafeMutablePointer(to: &peer) { p in
        p.withMemoryRebound(to: sockaddr.self, capacity: 1) { getpeername(fd, $0, &peerLength) }
    }
    guard peered == -1, errno == ENOTCONN else { return nil }
    return Int(UInt16(bigEndian: address.sin_port))
}

/// Every descriptor of this process that `listeningPort(of:)` places on `port`.
private func listenerFDs(port: Int) -> [Int32] {
    (0..<getdtablesize()).filter { listeningPort(of: $0) == port }
}

extension CommunityLANTests {

    // MARK: A stopped listener's fd stays open until its loop exits
    //
    // The accept thread is held inside its accepting announcement, between its stop-flag check
    // and poll(), while stop() runs up to its await. If stop() closed the listener now, the fd
    // number could be reused by any socket the process opens next, and the released thread
    // would go on to accept on that unrelated socket. The fd must stay open, and still be this
    // listener, until the thread exits; the thread then closes it before stop() returns.

    @Test("a stopped listener's fd stays open until the loop exits")
    func stoppedListenerFdStaysOpenUntilTheLoopExits() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            let releaseThread = DispatchSemaphore(value: 0)
            // Runs on the loop's dedicated thread, never on the pool. The 5 s bound
            // only frees that thread when the test fails before releasing it.
            await coord._setTestAcceptingSignal {
                accepting.continuation.yield()
                _ = releaseThread.wait(timeout: .now() + 5)
            }
            let startResult = await coord.start()
            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let port = URL(string: endpoint)?.port else {
                Issue.record("start failed: \(startResult)"); return
            }
            try await awaitAccepting(accepting.stream)

            let listeners = listenerFDs(port: port)
            #expect(listeners.count == 1, "expected one listener on port \(port), found fds \(listeners)")
            let listenFD = try #require(listeners.first, "no fd listens on port \(port) after start")

            let stopTask = Task { await coord.stop() }
            try await awaitStatusStopped(coord)

            #expect(fcntl(listenFD, F_GETFD) != -1,
                    "stop() closed listener fd \(listenFD) while its loop could still reach accept()")
            #expect(listeningPort(of: listenFD) == port,
                    "fd \(listenFD) is no longer the listener on port \(port) while stop() awaits its loop")

            releaseThread.signal()
            let stopped = try #require(await awaitBounded(stopTask),
                                       "stop() did not return within 5 seconds of the release")
            #expect(discriminator(stopped) == "stopped", "stop must return stopped, got \(stopped)")
            #expect(listenerFDs(port: port).isEmpty,
                    "a listener on port \(port) is still open after stop() returned")
        }
    }
}
