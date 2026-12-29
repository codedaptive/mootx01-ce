import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Tests for EstateMaintenanceReader — the production adapter that binds
/// `MaintenanceSubstrateReader` to a live GeniusLocusKit estate.
///
/// A live-estate daemon cycle emits decay proposals and writes a diary entry.
/// GeniusLocusKit's UnifiedAuditLogIntegrationTests.swift covers audit-chain integrity.
/// The live-estate test warms FDC before taking the shared Intellectus lock:
/// estate open/capture emit, and the daemon reports QID and node-invariant counters.
@Suite("EstateMaintenanceReader — production adapter integration")
struct EstateMaintenanceReaderTests {

    // MARK: - Infrastructure

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "maintenance-reader-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: captureNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: captureNow)
        return (kit, handle)
    }

    private func captureFrame(content: String, room: String = "test-room") -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("547"),
            addedBy: "reader-test",
            embeddingModelID: "test-model-v1"
        )
    }

    // MARK: - § 5  Integration: MaintenanceDaemon with production adapters

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // One maintenance-reader round trip runs the daemon cycle on both production adapters.
    @Test("integration: MaintenanceDaemon with production adapters triggers decay proposals and diary entry")
    func integrationDaemonCycleWithProductionAdapters() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()

            // File both drawers at `captureNow`; the cycle runs 100 s later,
            // so both are past the 1 s decay window.
            _ = try await kit.capture(handle, captureFrame(content: "decay candidate A"), now: captureNow)
            _ = try await kit.capture(handle, captureFrame(content: "decay candidate B"), now: captureNow)

            // Build production adapter pair.
            let reader = EstateMaintenanceReader(handle: handle, kit: kit)
            let sink = EstateMaintenanceSink(handle: handle, kit: kit)
            let policyStore = InMemoryMaintenancePolicyStore()
            let daemon = MaintenanceDaemon(reader: reader, sink: sink, policyStore: policyStore)

            // Set a 1 s decay window, shorter than the 100 s between filing and the cycle.
            try await daemon.registerMaintenancePolicy(
                decayWindowSeconds: 1.0
            )

            // Run the cycle 100 s after `captureNow`, when both drawers were filed,
            // so both are past the 1 s decay window.
            let cycleNow = captureNow.addingTimeInterval(100)
            let report = try await daemon.triggerMaintenanceCycle(now: cycleNow)

            // The cycle must emit a diary entry.
            #expect(report.diaryEntry.agentName == "maintenance-daemon")
            #expect(report.diaryEntry.topic == "maintenance-cycle")

            // The cycle must detect at least some decay candidates (>= 1) since the
            // drawers were captured before `now` and the decay window is 1 second.
            #expect(report.decayCandidates >= 1, "at least one decay candidate expected")

            // Diary entry must be in the estate.
            let diaryEntries = try await kit.readDiaryEntries(
                in: handle,
                agentName: "maintenance-daemon",
                lastN: 10,
                now: cycleNow
            )
            #expect(diaryEntries.count == 1, "exactly one diary entry per cycle")
            #expect(diaryEntries[0].topic == "maintenance-cycle")
        }
    }
}
