// AutonomicGovernorTests.swift: the suite, dreaming cadence, the no-scheduler
// signal skip, and the graph-analytics duty.

import Testing
import Foundation
import CognitionKit
import GeniusLocusKit
import LatticeLib
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import AriaMCPTestSupport
@testable import AriaMCP

/// Deterministic coverage for the resident Autonomic Governor: cadence firing
/// with an injected clock, and the benign no-scheduler skip for standing
/// signals. The loop itself (`run()`) is a thin Task.sleep wrapper over
/// `tick(now:)`; these drive `tick(now:)` directly so there are no wall-clock
/// sleeps. The two topology tests that wait a fixed time for the detached duty
/// (the gate-false skip and the restart skip) are in the integration target
/// (Tests/Integration/AriaMCPIntegrationTests/AutonomicGovernorIntegrationTests.swift).
/// The topology snapshot duty and the autonomic loop (pool reducer, governor tick
/// emission, in-session learning) are in this suite's extensions,
/// `AutonomicGovernorTests+TopologySnapshot.swift` and `AutonomicGovernorTests+AutonomicLoop.swift`.
@Suite("Autonomic governor", .serialized, .scratchDirectory)
struct AutonomicGovernorTests {

    /// Seed the dreaming queue with one item so the REM-ALPHA pending-count gate
    /// (NEURONKIT_SPEC §12.2) opens: capture two distinct drawers, then fire
    /// one external-origin recall, which mounts the dreaming queue and enqueues a
    /// DreamingItem (pending → 1). The cycle drains the queue when it fires, so a
    /// later fire-tick must re-seed.
    private func seedDreamingQueue(
        _ kit: GeniusLocusKit, _ handle: EstateHandle
    ) async throws {
        _ = try await kit.capture(handle, CaptureFrame(
            content: "ag-dream-seed-alpha", channel: .typed, room: "ag-dream-room",
            latticeAnchor: .udc("000"), addedBy: "ag-test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "ag-dream-seed-beta", channel: .typed, room: "ag-dream-room",
            latticeAnchor: .udc("000"), addedBy: "ag-test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)
        // External-origin recall enqueues one DreamingItem (B-10a: only external
        // recalls write dreaming items).
        _ = try await kit.recall(handle, GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc),
            mode: .locusOnly, scoring: .raw, limit: 50,
            fallback: .failClosed, origin: .external), now: pinnedCaptureInstant)
    }

    @Test func firstTickFiresDreaming() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let governor = AutonomicGovernor(kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil)
        // Dreaming fires on the first due tick ONLY when the dreaming
        // queue has pending work. Seed one item so the REM-ALPHA gate opens.
        try await seedDreamingQueue(kit, handle)
        let report = await governor.tick(now: Date(timeIntervalSince1970: 1_000_000))
        #expect(report.dreamingFired)
    }

    @Test func dreamingRespectsCadence() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let governor = AutonomicGovernor(kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil)
        let t0 = Date(timeIntervalSince1970: 2_000_000)
        try await seedDreamingQueue(kit, handle)
        let first = await governor.tick(now: t0)
        #expect(first.dreamingFired)
        try await seedDreamingQueue(kit, handle)
        let early = await governor.tick(now: t0.addingTimeInterval(299))
        #expect(!early.dreamingFired)
        let due = await governor.tick(now: t0.addingTimeInterval(300))
        #expect(due.dreamingFired)
    }

    @Test func signalTickBenignWhenNoSchedulerRegistered() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let governor = AutonomicGovernor(kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil)
        // No standing signal registered → signalTick throws schedulerNotStarted,
        // which the governor treats as a benign skip: tick returns normally with
        // signalsTicked == false, never throwing or spamming.
        let report = await governor.tick(now: Date(timeIntervalSince1970: 3_000_000))
        #expect(!report.signalsTicked)
    }

    // MARK: - § 4 — Graph analytics

    @Test func graphAnalyticsFiredOnFirstTick() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        // graphAnalyticsIntervalMs: 0 → every tick fires immediately.
        let governor = AutonomicGovernor(kit: kit, handle: handle, graphAnalyticsIntervalMs: 0, poolDirectory: nil, poolTableArtifactURL: nil)
        let report = await governor.tick(now: Date(timeIntervalSince1970: 4_000_000))
        #expect(report.graphAnalyticsFired)
    }

    @Test func graphAnalyticsRespectsInterval() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let governor = AutonomicGovernor(
            kit: kit, handle: handle, graphAnalyticsIntervalMs: 600_000,
            poolDirectory: nil, poolTableArtifactURL: nil)
        let t0 = Date(timeIntervalSince1970: 5_000_000)
        let first = await governor.tick(now: t0)
        #expect(first.graphAnalyticsFired)
        let early = await governor.tick(now: t0.addingTimeInterval(599))
        #expect(!early.graphAnalyticsFired)
        let due = await governor.tick(now: t0.addingTimeInterval(600))
        #expect(due.graphAnalyticsFired)
    }

    @Test func graphAnalyticsHandlerOnEmptyEstateCompletesWithoutError() async throws {
        // An estate with no drawers has no wings. The injected handler (the
        // CognitionKit-based Keystones + ConstellationLens closure) must return
        // without throwing when there are no wings — C-16: empty nodeIDs → empty
        // results, not an error. The handler is the injection seam that keeps
        // NeuronKit free of CognitionKit (CognitionKit imports NeuronKit, so the
        // reverse would invert the layer stack).
        let (kit, handle) = try await makeGovernorEstate()
        let handler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void) = { kit, handle, now in
            let drawers = try await kit.allDrawers(in: handle)
            let activeDrawers = drawers.filter { $0.tombstonedAt == nil }
            let nodeNames = try await kit.resolveNodeNames(
                handle, parentNodeIds: activeDrawers.map(\.parentNodeId))
            let wings = Set(activeDrawers.compactMap { nodeNames[$0.parentNodeId]?.wing }).sorted()
            for wing in wings {
                // Thread `now` from the handler parameter so telemetry carries the correct timestamp.
                _ = try await Keystones.run(kit: kit, handle: handle, wing: wing, topK: 100, now: now)
                _ = try await ConstellationLens.run(kit: kit, handle: handle, wing: wing, now: now)
            }
        }
        try await handler(kit, handle, Date(timeIntervalSince1970: 6_000_000))
    }

    @Test func graphAnalyticsHandlerOnEstateWithWingCompletesWithoutError() async throws {
        // Capture a drawer so there is one wing. The injected handler must complete
        // without error: a wing with no tunnels yields empty Keystones / Constellation
        // results — not an error (C-16).
        let (kit, handle) = try await makeGovernorEstate()
        _ = try await kit.capture(handle, CaptureFrame(
            content: "test memory",
            channel: .typed,
            room: "room-a",
            latticeAnchor: .udc("004"),
            addedBy: "graph-analytics-test",
            embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)
        let handler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void) = { kit, handle, now in
            let drawers = try await kit.allDrawers(in: handle)
            let activeDrawers = drawers.filter { $0.tombstonedAt == nil }
            let nodeNames = try await kit.resolveNodeNames(
                handle, parentNodeIds: activeDrawers.map(\.parentNodeId))
            let wings = Set(activeDrawers.compactMap { nodeNames[$0.parentNodeId]?.wing }).sorted()
            for wing in wings {
                // Thread `now` from the handler parameter so telemetry carries the correct timestamp.
                _ = try await Keystones.run(kit: kit, handle: handle, wing: wing, topK: 100, now: now)
                _ = try await ConstellationLens.run(kit: kit, handle: handle, wing: wing, now: now)
            }
        }
        try await handler(kit, handle, Date(timeIntervalSince1970: 7_000_000))
    }
}
