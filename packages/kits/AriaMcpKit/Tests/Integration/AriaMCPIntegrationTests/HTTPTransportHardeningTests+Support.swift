// The HTTP transport hardening suite's loopback server harness, shared by the round-trip counter and SSE gate tests.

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

extension HTTPTransportHardeningTests {
    /// Start an HTTPServer with a caller-supplied ConcurrencyGate and an optional
    /// SSE gate. Returns the bound port, a stop closure, and `served`, which
    /// yields one element per accepted connection once its handling is
    /// finished: after `HTTPServer.serve` returns (all of its defers have run),
    /// or after the shed response is sent.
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
    ) throws -> (port: UInt16, stop: () -> Void, served: AsyncStream<Void>) {
        let (served, servedContinuation) = AsyncStream<Void>.makeStream()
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
                    servedContinuation.yield()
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
                        servedContinuation.yield()
                    }
                }
            }
        }
        thread.name = "aria-mcp.hardening.test.accept"
        thread.start()
        return (port, { close(listenFD) }, served)
    }
}
