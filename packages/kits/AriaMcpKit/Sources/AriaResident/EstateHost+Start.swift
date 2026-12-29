// EstateHost+Start.swift
import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

extension EstateHost {
    /// Test seam: adds one worker whose loop calls `body` once per claim, with
    /// the same stop discipline as a duty worker (stop checked at the top of
    /// each iteration, the claim never cancelled). Must be called before
    /// `start()`; the body is launched by `start()`.
    func addTestWorker(_ body: @escaping @Sendable () async -> Void) {
        testWorkerBodies.append(body)
    }

    // MARK: start

    /// Wires and launches the estate's resident work.
    ///
    /// For a `.host` host this first writes the marker (a write failure throws
    /// before anything else starts), then declares the serve transport resident
    /// and, when configured, launches the derived-accelerator rebuild. For every
    /// host it installs the per-estate wiring, registers the standing signals
    /// and starts the governor and the workers.
    ///
    /// - Throws: `EstateHostError.stopped` after `stop()`;
    ///   `EstateHostError.markerWriteFailed` when the marker cannot be written.
    /// A start that throws has already stopped the host: nothing it started is
    /// left running, a host-owned estate is closed, and a later start throws
    /// `EstateHostError.stopped`.
    func start() async throws {
        switch phase {
        case .stopped:
            throw EstateHostError.stopped
        case .running:
            return
        case .starting:
            // A second caller joins the start in flight.
            try await startTask?.value
            return
        case .idle:
            break
        }
        phase = .starting
        let task = Task { try await self.launch() }
        startTask = task
        do {
            try await task.value
            // A stop that was queued behind this start may already have moved the
            // phase on; only a start that is still the latest word becomes running.
            if phase == .starting { phase = .running }
        } catch {
            // A failed start stops the host the way a normal shutdown does: a
            // host-owned estate is closed, a marker written so far is removed,
            // and the host ends stopped, so a later start is refused.
            startTask = nil
            _ = await stop()
            throw error
        }
    }
}
