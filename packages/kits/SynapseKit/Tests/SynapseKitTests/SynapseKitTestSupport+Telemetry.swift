// SynapseKitTestSupport+Telemetry.swift
//
// The setup of the five SynapseKitTelemetry suites (SynapseKitTelemetryDisabledTests,
// SynapseKitTelemetryEnabledTests, SynapseKitTelemetryShapeTests, SynapseKitTelemetryConformanceTests
// and SynapseKitTelemetryIsolationTests; one file each, the shape suite with +KeywordAndBatch): the
// fresh store and the test engram. What the suites test and how they isolate their captures:
//
// Integration tests for the IntellectusLib telemetry emitted by VectorStore.
//
// §1 Disabled gate: with monitoring OFF, VectorStore operations must
//    not emit any metrics and results must be unchanged.
// §2 Enabled gate: with monitoring ON and a capturing sink, the correct
//    metrics arrive with the expected shapes after each operation.
// §3 Metric shapes: tags, names, and values conform to the
//    synapsekit.* namespace spec.
// §4 Conformance: results are byte-identical whether or not monitoring
//    is enabled — telemetry MUST NOT affect VectorStore behavior.
// §5 Capture isolation: a capture holds only the samples its own task emits.
//
// Isolation:
//   Intellectus is a process-wide singleton with one enabled flag and one
//   installed sink. Each test body captures its samples with
//   withTelemetryCapture (TelemetryCapture.swift). The installed sink routes
//   every sample to the capture bound to the task that emitted it, and drops
//   a sample from a task with no binding, so an emitter running beside a
//   test cannot reach that test's capture.
//
//   Delivery is synchronous: Intellectus.report hands the sample to the sink
//   on the emitting task before it returns, so the task-local binding is in
//   scope at the moment of delivery.
//
//   The enabled flag is still process-wide. Store creation and schema opening
//   run before the lock and capture. GlobalTestLock.shared protects flag changes
//   and the operations that depend on them, through the deferred reset. Capture
//   assertions can run after release: other tasks cannot emit into this capture.
//   Use withLock for the lock, not a deferred release.
//
//   Every enable is followed at once by a deferred disable, so a body that
//   throws still leaves monitoring off for the next test.
//
//   Lower-layer kits (SubstrateKernel via EngramLib) emit their own metrics
//   when monitoring is enabled, on the task that calls the kernel factory.
//   substrate.kernel.backend_selected fires inside
//   PortableKernel.kernelForCurrentPlatform(), so it reaches a test's capture
//   only when that test's own task builds the kernel. Count assertions filter
//   to the synapsekit.* namespace so those emissions are never counted.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - Helper: fresh store

/// Creates a fresh scratch-SQLite-backed VectorStore for each test.
func makeFreshStore() async throws -> VectorStore {
    let storage = try makeScratchStorage()
    try await storage.open(schema: VectorStore.schemaDeclaration)
    return VectorStore(storage: storage)
}

/// A fixed deterministic Engram for tests.
let testEngram = Engram(
    blocks: 0xCAFE_BABE_DEAD_BEEF,
            0x0123_4567_89AB_CDEF,
            0xFFFF_0000_FFFF_0000,
            0x0000_FFFF_0000_FFFF
)
