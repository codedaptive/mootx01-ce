// Integration test: it binds and drives a real loopback socket. Under a
// saturated gate (maxConcurrent 1, maxQueued 1, A and B admitted with their
// bodies held), the overflow connection C reads a 503 with Retry-After and
// service_unavailable on the wire; then both bodies are released, A and B drain
// with 200 and the gate depth returns to 0. It has no time bound: a 503 read at
// all, with both bodies still held until after C's checks, proves C was
// answered while both admissions were live, so the test checks an outcome and
// never a speed. The harness is HTTPTransportSaturationTests+Support.swift.
// Its read timeouts and the gate-depth wait's deadline only stop a broken test.
//
// The Rust twin, rust/tests/integration/http_transport_saturation_tests.rs
// saturation_overflow_reads_503_on_wire_while_slot_holder_in_flight, is in the
// Rust integration program.

import Testing
import Foundation
import LoopbackHTTP
import AriaMCPTestSupport
import Synchronization
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("HTTP transport saturation", .serialized)
struct HTTPTransportSaturationTests {

    // MARK: - End-to-end saturation proof: +1 reads 503 ON THE WIRE

    /// End-to-end saturation proof: the overflow (+1) connection reads its 503
    /// response ON THE WIRE while the slot-holder is still in-flight.
    ///
    /// Pinned proof: "saturation: maxConcurrent + maxQueued + 1 → the +1 gets
    /// the SHED RESPONSE in BOTH ports — observed ON THE WIRE, not hidden in the OS
    /// backlog."
    ///
    /// Shape (gate: maxConcurrent=1, maxQueued=1):
    ///
    ///   A and B (both admitted, both bodies held):
    ///     - Each connects and sends headers only; each body is withheld until
    ///       after C reads its 503.
    ///     - tryEnqueue succeeds for each on the accept thread (depth→1, then
    ///       depth→2, within maxConcurrent+maxQueued=2).
    ///     - Admission order does not fix worker-start order: either spawned Task
    ///       may win await waitForSlot and hold the one running slot, suspended in
    ///       the off-pool read waiting for its body; the other suspends in the
    ///       soft queue. Neither can finish while its body is held, so depth
    ///       stays at 2 until the test releases them.
    ///
    ///   C (+1 overflow):
    ///     - Connects AFTER the gate depth reaches 2 (A and B both admitted).
    ///     - C reads 503 + Retry-After from the wire.
    ///
    /// Wire proof: C's 503 is observed before either body is released. Both
    /// bodies are held until the test releases them, after C's checks, so a 503
    /// read at all proves it arrived while both admissions were live. C's 2 s
    /// read timeout only bounds a broken run: if C waited for a slot instead,
    /// its read would time out with no 503.
    ///
    /// Drain check: after C confirms its 503, both bodies are released. Both
    /// workers complete, in either order; A and B both read 200.
    @Test("End-to-end saturation: overflow +1 reads 503 on the wire while slot-holder is in-flight")
    func saturationOverflowReads503OnWireWhileSlotHolderInFlight() async throws {
        let dispatcher = try await MCPNumberTokenFixture.makeDispatcher()

        // Tiny gate: 1 concurrency slot + 1 soft-queue slot = total depth 2.
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 1)
        let (port, stop) = try startServing(dispatcher, gate: gate)
        defer { stop() }

        // Allow the accept loop thread to reach accept() before clients connect.
        try await Task.sleep(nanoseconds: 5_000_000)  // 5 ms

        // ── A (admitted, body held) ───────────────────────────────────────────
        // Send headers only; body withheld until after C reads its 503.
        // Shared state between the background Thread and the async test is held
        // in an `@unchecked Sendable` class (SatShared), so both the Thread closure
        // and the async context capture the same instance.
        final class SatShared: @unchecked Sendable {
            var releaseA: Bool = false
            var aDone: Bool    = false
            var aStatus: Int   = 0
        }
        let shared = SatShared()

        let aBody = #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#
        let aHead = "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: \(aBody.utf8.count)\r\n\r\n"
        let aFD = socket(AF_INET, SOCK_STREAM, 0)
        var aAddr = sockaddr_in()
        aAddr.sin_family = sa_family_t(AF_INET)
        aAddr.sin_port = port.bigEndian
        aAddr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        _ = withUnsafePointer(to: &aAddr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(aFD, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
        }
        // Send A's headers immediately (declares Content-Length; server blocks reading body).
        POSIXSocket.sendAll(aFD, Data(aHead.utf8))

        // Background thread: polls shared.releaseA, sends body, reads response, sets shared.aDone.
        // Using @unchecked Sendable class + explicit thread-safe access discipline.
        let aFDCapture = aFD
        let aBodyBytes = Data(aBody.utf8)
        Thread.detachNewThread { [shared] in
            // Poll for release (10 ms intervals, 60 s max) — avoids DispatchSemaphore.wait
            // in the async test while still blocking this background Thread. The cap
            // only frees a broken test's thread; it is longer than the two 15 s
            // gate-depth waits, so A's body is never sent before C has been checked.
            let deadline = Date().addingTimeInterval(60)
            while !shared.releaseA && Date() < deadline {
                Thread.sleep(forTimeInterval: 0.010)
            }
            POSIXSocket.sendAll(aFDCapture, aBodyBytes)
            var resp = Data()
            while let chunk = POSIXSocket.recv(aFDCapture, max: 65536), !chunk.isEmpty {
                resp.append(chunk)
            }
            close(aFDCapture)
            let headText = String(data: resp, encoding: .utf8) ?? ""
            let firstLine = headText.split(separator: "\r\n").first.map(String.init) ?? ""
            let parts = firstLine.split(separator: " ")
            shared.aStatus = parts.count >= 2 ? (Int(parts[1]) ?? 0) : 0
            shared.aDone = true
        }

        // Gate depth must reach 1 before B connects: A admitted.
        try await waitForGateDepth(gate, 1, "A admitted before B connects")

        // ── B (admitted, body held) ───────────────────────────────────────────
        // Headers only, like A: tryEnqueue succeeds (depth→2). Either A's or B's
        // Task may hold the running slot; with both bodies held, neither can
        // finish and drop the depth before C's checks.
        let bBody = #"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#
        let bHead = "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: \(bBody.utf8.count)\r\n\r\n"
        let bFD = socket(AF_INET, SOCK_STREAM, 0)
        var bAddr = sockaddr_in()
        bAddr.sin_family = sa_family_t(AF_INET)
        bAddr.sin_port = port.bigEndian
        bAddr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        _ = withUnsafePointer(to: &bAddr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(bFD, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
        }
        POSIXSocket.sendAll(bFD, Data(bHead.utf8))

        // Gate depth must reach 2 before C connects: A and B both admitted, one
        // holding the running slot and one queued.
        try await waitForGateDepth(gate, 2, "A and B admitted before C connects")

        // ── C (+1 overflow) ───────────────────────────────────────────────────
        let cFD = socket(AF_INET, SOCK_STREAM, 0)
        var cAddr = sockaddr_in()
        cAddr.sin_family = sa_family_t(AF_INET)
        cAddr.sin_port = port.bigEndian
        cAddr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        _ = withUnsafePointer(to: &cAddr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(cFD, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
        }

        // Set a 2 s read timeout, the bound on C's wait for the 503.
        var tv = timeval(tv_sec: 2, tv_usec: 0)
        setsockopt(cFD, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

        var cResp = Data()
        while let chunk = POSIXSocket.recv(cFD, max: 65536), !chunk.isEmpty {
            cResp.append(chunk)
        }
        close(cFD)

        // Wire assertions: 503 + Retry-After + service_unavailable on the wire.
        let cText = String(data: cResp, encoding: .utf8) ?? ""
        #expect(cText.contains("503"), "overflow +1 must read 503 from the wire; got: \(cText.prefix(300))")
        #expect(cText.contains("Retry-After"), "overflow +1 must read Retry-After from the wire; got: \(cText.prefix(300))")
        #expect(cText.contains("service_unavailable"), "overflow +1 must read service_unavailable from the wire; got: \(cText.prefix(300))")

        // ── Drain: release both bodies → A and B complete ─────────────────────
        // Signal A's background thread to send its body, and send B's body here.
        // Both are released before waiting on either, because either one may be
        // queued behind the other's running slot.
        shared.releaseA = true
        POSIXSocket.sendAll(bFD, Data(bBody.utf8))

        // Wait for A to finish (bounded: 3 s, polling at 10 ms intervals).
        let aPollDeadline = ContinuousClock.now + .seconds(3)
        while !shared.aDone && ContinuousClock.now < aPollDeadline {
            try await Task.sleep(nanoseconds: 10_000_000)  // 10 ms
        }
        #expect(shared.aDone, "A (admitted) must complete within 3 s after body release")
        let aStatus = shared.aStatus
        #expect(aStatus == 200, "A (admitted) must complete with HTTP 200; got \(aStatus)")

        // Wait for B to complete (bounded: 3 s via read timeout on bFD).
        var bTv = timeval(tv_sec: 3, tv_usec: 0)
        setsockopt(bFD, SOL_SOCKET, SO_RCVTIMEO, &bTv, socklen_t(MemoryLayout<timeval>.size))
        var bResp = Data()
        while let chunk = POSIXSocket.recv(bFD, max: 65536), !chunk.isEmpty {
            bResp.append(chunk)
        }
        close(bFD)
        let bText = String(data: bResp, encoding: .utf8) ?? ""
        let bFirstLine = bText.split(separator: "\r\n").first.map(String.init) ?? ""
        let bParts = bFirstLine.split(separator: " ")
        let bStatus = bParts.count >= 2 ? (Int(bParts[1]) ?? 0) : 0
        #expect(bStatus == 200, "B (admitted) must drain and complete with HTTP 200; got \(bStatus) — response: \(bText.prefix(300))")

        // Gate must drain to 0 once both Tasks' deferred gate.release() has run.
        try await waitForGateDepth(gate, 0, "after all connections complete")
    }
}
