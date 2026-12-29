// The HTTP transport saturation suite's harness: the loopback server on a caller's gate
// and the wait for a gate depth. Its dispatcher is MCPNumberTokenFixture.makeDispatcher
// (Tests/AriaMCPTestSupport).

import Testing
import Foundation
import LoopbackHTTP
import Synchronization
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPTransportSaturationTests {
    /// Start an HTTPServer with a caller-supplied ConcurrencyGate and an optional
    /// SSE gate. Returns the bound port and a stop closure.
    ///
    /// Mirrors `HTTPServer.run()`'s two-phase gate protocol:
    ///   1. `tryEnqueue()` on the accept thread (non-blocking depth check).
    ///   2. `await waitForSlot()` inside the spawned Task (async suspension —
    ///      Task suspends and frees its cooperative-pool thread until a slot
    ///      is available).
    func startServing(
        _ dispatcher: ARIA_MCPDispatcher,
        gate: ConcurrencyGate,
        sseGate: ConcurrencyGate = globalSSEConcurrencyGate
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(
            dispatcher: dispatcher,
            port: 0,
            concurrencyGate: gate,
            sseConcurrencyGate: sseGate
        )
        let (listenFD, port) = try server.bind()
        let thread = Thread {
            while let cfd = POSIXSocket.acceptOne(listenFD) {
                // Phase 1 (accept thread, NON-BLOCKING): depth check only.
                if !gate.tryEnqueue() {
                    _ = globalShedCounter.add(1, ordering: .relaxed)
                    shedResponse().send(fd: cfd)
                    close(cfd)
                } else {
                    // Phase 2 (inside Task): await waitForSlot() suspends the Task
                    // (freeing its cooperative-pool thread) until a slot is free.
                    Task {
                        await HTTPServer.serve(
                            cfd,
                            dispatcher: dispatcher,
                            maxBodyBytes: 4 * 1024 * 1024,
                            gate: gate,
                            sseGate: sseGate
                        )
                    }
                }
            }
        }
        thread.name = "aria-mcp.hardening.test.accept"
        thread.start()
        return (port, { close(listenFD) })
    }

    /// Wait for an observable admission/release event, not a scheduler-sized delay.
    /// The deadline bounds a broken test; it is not a request-latency assertion.
    /// The gate exposes only a depth snapshot, not a change notification, so
    /// admission and release have no event this test can wait on directly.
    func waitForGateDepth(
        _ gate: ConcurrencyGate,
        _ expected: Int,
        _ context: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let deadline = ContinuousClock.now + .seconds(15)
        var seen = gate.currentDepth
        while seen != expected {
            try #require(
                ContinuousClock.now < deadline,
                "gate depth must reach \(expected) (\(context)); last saw \(seen)",
                sourceLocation: sourceLocation
            )
            try await Task.sleep(for: .milliseconds(5))
            seen = gate.currentDepth
        }
    }
}
