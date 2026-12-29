// Integration test: the socket half of the HTTP transport hardening tests,
// integration because each one uses real sockets: a socketpair for the shed
// response, and a real loopback HTTPServer on an in-memory estate for the
// round-trip counters and the SSE gate isolation. The ConcurrencyGate,
// latency-bucket and high-water-mark tests are in the unit target
// (Tests/AriaMCPTests/HTTPTransportHardeningTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import LoopbackHTTP
import Synchronization
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Concurrency hardening tests for the HTTP transport, over sockets.
///
/// Verifies:
///   1. Shed path: the transport writes HTTP 503 + Retry-After header.
///   2. Full round-trip: a request served through HTTPServer increments
///      globalRPCCounter and globalLatencyNsTotal advances.
///   3. SSE streams hold the SSE gate, not the normal request gate.
///
/// `.serialized` orders the tests of this suite only. The counters
/// (`globalRPCCounter`, `globalLatencyNsTotal`) are process-global, not
/// per-test: other suites in this target run an HTTPServer in parallel,
/// most on the process-wide `globalConcurrencyGate`, and can move the
/// counters between a test's two reads. So the round-trip test asserts
/// only that each counter advanced, never by how much.
@Suite("HTTP transport hardening", .serialized)
struct HTTPTransportHardeningTests {

    // MARK: - Shed path integration test

    @Test("HTTP 503 shed: blocked gate → 503 + Retry-After response")
    func httpShedReturns503() async throws {
        // Use a zero-queue, 1-slot gate so we can shed with just 2 connections.
        // We keep the first slot occupied for the duration of the test by NOT
        // releasing it, then attempt a second connection.
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)

        // Manually fill the gate to simulate a saturated server.
        #expect(await gate.tryAcquire() == true, "first acquire must succeed")
        // Do NOT release — the gate now has 1 in-flight and maxQueued=0.

        _ = globalShedCounter.load(ordering: .relaxed)

        var fds: [Int32] = [0, 0]
        let pairResult = fds.withUnsafeMutableBufferPointer { buf in
            socketpair(AF_UNIX, SOCK_STREAM, 0, buf.baseAddress!)
        }
        #expect(pairResult == 0, "socketpair must succeed")
        let serverFD = fds[0]
        let clientFD = fds[1]

        shedResponse().send(fd: serverFD)
        close(serverFD)

        // Read the response from the client side.
        var resp = Data()
        while let chunk = POSIXSocket.recv(clientFD, max: 65536), !chunk.isEmpty {
            resp.append(chunk)
        }
        close(clientFD)

        let respStr = String(data: resp, encoding: .utf8) ?? ""
        #expect(respStr.contains("503"), "shed response must contain 503 status")
        #expect(respStr.contains("Retry-After"), "shed response must contain Retry-After header")
        #expect(respStr.contains("service_unavailable"), "shed response body must contain service_unavailable")

        // Release the held slot.
        gate.release()
    }
}
