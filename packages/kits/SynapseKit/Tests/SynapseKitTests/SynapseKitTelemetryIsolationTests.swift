// SynapseKitTelemetryIsolationTests.swift
//
// §5 of the VectorStore telemetry tests: capture isolation. Isolation rules and the shared helpers:
// SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - §5 Capture isolation

/// A capture holds only the samples emitted on its own task. A sample from
/// a detached task, which does not inherit task-locals, must not reach it.
@Suite("§5 SynapseKitTelemetry — capture isolation", .serialized, .scratchDirectory)
struct SynapseKitTelemetryIsolationTests {

    /// One emission on the body's task and one from a Task.detached on a
    /// separate store. The capture must hold exactly the body's own sample.
    @Test("a detached task's emission does not reach the body's capture")
    func detachedEmissionStaysOutOfBodyCapture() async throws {
        let bodyStore = try await makeFreshStore()
        let detachedStore = try await makeFreshStore()
        try await withTelemetryCapture { sink in
            try await GlobalTestLock.shared.withLock {
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }

                try await bodyStore.addVector(
                    itemID: "body-1",
                    engram: testEngram,
                    modelID: "minilm",
                    modelVersion: "1.0",
                    filedAt: Date(timeIntervalSince1970: 1_700_000_000)
                )

                // Task.detached starts with no task-locals, so this emission
                // has no capture bound to it and must be dropped.
                try await Task.detached {
                    try await detachedStore.addVector(
                        itemID: "detached-1",
                        engram: testEngram,
                        modelID: "minilm",
                        modelVersion: "1.0",
                        filedAt: Date(timeIntervalSince1970: 1_700_000_001)
                    )
                }.value
            }

            let inserts = sink.samples(prefix: "synapsekit.index.insert_latency_ms")
            #expect(inserts.count == 1,
                "capture must hold only the body's own insert sample; got \(inserts.count)")
        }
    }
}
