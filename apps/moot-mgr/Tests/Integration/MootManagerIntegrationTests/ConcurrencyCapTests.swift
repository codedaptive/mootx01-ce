// ConcurrencyCapTests.swift
//
// The server sheds connections beyond its cap with HTTP 503 and frees a slot when one completes.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Concurrency cap tests

// This test verifies the server's shed behaviour:
//   (b) Connections beyond cap=2 are shed with HTTP 503 + Retry-After.
//   (c) Completing a connection frees its slot so a new one is accepted.
// (a), the MootMgrConnGate depth tracking and shed at cap with no socket, is in
// the unit target's HTTPReadAPITests.swift.
//
// The server-level test fills cap=2 with incomplete requests, then observes a
// shed response. After closing those clients it polls for successful admission:
// client EOF and the server Tasks' slot release are separate asynchronous events.

@Suite("Concurrency cap")
struct ConcurrencyCapTests {

    /// Server-level test: connections beyond cap=2 are shed with HTTP 503.
    /// Completing a connection frees a slot so the next one is accepted.
    @Test("Excess connections are shed with HTTP 503")
    func excessConnectionsAreShed503() async throws {
        // Build a host with an explicit cap of 2.
        let capEstates = integrationTempEstatesDir(tag: "mm-cap-estates")
        let cfg = ResidentHostConfig(
            manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "cap-test"),
                                   retentionWindow: 1000),
            httpPort: 0,
            controlToken: "test-token-0123456789abcdef",
            controlSocketPath: integrationTempSocketPath(tag: "mm-cap"),
            estatesDirectory: capEstates,
            httpMaxConnections: 2,
            estateKeyService: testEstateKeyService(for: capEstates),
            postureSource: .defaultEstate
        )
        let host = makeTestHost(config: cfg, startInstant: Date(timeIntervalSince1970: 1000),
                                clock: { Date(timeIntervalSince1970: 2000) })
        try await startTestHost(host)
        let port = await host.boundHTTPPort()
        defer { Task { await host.stop() } }

        // Open two raw TCP connections and send only partial HTTP requests (no
        // CRLF CRLF terminator) so the server's `read(_:fd:)` blocks in the
        // header-read loop. This keeps both worker tasks alive, holding their
        // gate slots, while the third connection attempt arrives.
        let fd1 = socket(AF_INET, SOCK_STREAM, 0)
        let fd2 = socket(AF_INET, SOCK_STREAM, 0)
        var holdersClosed = false
        defer {
            if !holdersClosed { Darwin.close(fd1); Darwin.close(fd2) }
        }

        func connectLoopback(_ fd: Int32, port: UInt16) {
            var addr = sockaddr_in()
            addr.sin_family = sa_family_t(AF_INET)
            addr.sin_port = port.bigEndian
            addr.sin_addr.s_addr = inet_addr("127.0.0.1")
            withUnsafePointer(to: &addr) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                    _ = Darwin.connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
                }
            }
        }

        // The holders write through the loopback client's SIGPIPE-safe path: a
        // write into a connection the server has already closed must fail with
        // EPIPE, not terminate the test process.
        try #require(loopbackClientDisableSIGPIPE(fd1), "disable SIGPIPE on holder 1")
        try #require(loopbackClientDisableSIGPIPE(fd2), "disable SIGPIPE on holder 2")
        let partial = Array("GET /api/server HTTP/1.1\r\nHost: 127.0.0.1\r\n".utf8)

        connectLoopback(fd1, port: port)
        _ = partial.withUnsafeBytes { loopbackClientWriteAll(fd1, $0) }

        connectLoopback(fd2, port: port)
        _ = partial.withUnsafeBytes { loopbackClientWriteAll(fd2, $0) }

        // The accept loop reserves slots in connection order before spawning
        // the handlers, so the next connection follows both slot reservations.

        // Third connection: gate is at cap — must be shed with HTTP 503 and
        // Retry-After: 1. integrationLoopbackRequest drops response headers, so this one goes
        // through loopbackHTTP, which returns them with lowercased keys.
        let shed = try await loopbackHTTP(port: port, method: "GET", path: "/api/server")
        #expect(shed.status == 503, "connection beyond cap should be shed with 503, got \(shed.status)")
        #expect(shed.headers["retry-after"] == "1",
                "shed 503 should carry Retry-After: 1, got headers: \(shed.headers)")
        #expect(shed.body.contains("service_unavailable") || shed.body.contains("retry_after"),
                "503 body should contain shed fields, got: \(shed.body)")

        // Closing fd1 and fd2 causes the server's header-read to hit EOF; the
        // Tasks finish and their defer{ gate.release() } runs.
        Darwin.close(fd1)
        Darwin.close(fd2)
        // Descriptor numbers may be reused immediately by another parallel test;
        // the defer must not close these numbers again after the next await.
        holdersClosed = true

        // A closed client must pass through the read worker, actor and Task defer
        // before its slot is released. Observe admission instead of assuming a
        // fixed delay. Shed probes reserve no slot; two seconds is a failure
        // ceiling, not a mandatory wait, and non-503 errors still fail below.
        var status4 = 503
        let deadline = ContinuousClock.now + .seconds(2)
        while true {
            (status4, _) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/server")
            if status4 != 503 || ContinuousClock.now >= deadline { break }
            try await Task.sleep(for: .milliseconds(5))
        }
        #expect(status4 == 200, "post-release connection should succeed with 200, got \(status4)")
    }
}
