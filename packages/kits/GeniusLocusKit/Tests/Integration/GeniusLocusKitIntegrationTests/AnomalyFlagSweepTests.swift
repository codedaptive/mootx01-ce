// AnomalyFlagSweepTests.swift
//
// Integration tests for the anomaly-flag sweep and the incremental anomaly duty (§11.18).
//
// Coverage:
//   1. anomalyFlagSweepFlagsOutlier — 5 near-identical drawers + 1 outlier
//      in the same room. After the sweep, exactly the outlier has bit 26 set.
//   2. anomalyDutyScoresOnlyTouchedRooms — the duty owes a room until it is
//      scored, then only after a write touches it again.
//   3. freshEstateSweepConvergesWithoutRelisting — a fresh estate's sweep
//      converges in about owed / batch batches, listing each room once.
//   4. aWriteAfterAWholeSweepIsOwed — a write after a whole-estate sweep is
//      owed by the duty, and the duty's flags are the sweep's.
//   5. anomalyDutyKeepsOwedSetBetweenBatches — a partial batch leaves the
//      remainder in order, and a write puts a scored container back.
//   6. anomalousFilterAdmitsSweepResults — nil passes baseline hits through; true/false partition them by the swept outlier.
//
// Cohort design for test 1:
//   5 near-identical items + 1 fully different outlier in room "test-cohort".
//   With 6 drawers where similarity(cohort, cohort) ≈ 0.95 and
//   similarity(cohort, outlier) ≈ 0.0:
//     cohort cohesion ≈ (4 × 0.95 + 0.0) / 5 ≈ 0.76
//     outlier cohesion ≈ 0.0
//     mean ≈ (5 × 0.76 + 0.0) / 6 ≈ 0.633
//     stddev ≈ 0.283
//     z_outlier ≈ (0.0 − 0.633) / 0.283 ≈ −2.24  ← below default threshold 2.0
//     z_cohort ≈ +0.45 ← above threshold (not flagged)
//
// Tests use the GeniusLocusKit.provision path to get a fully-open estate.
// Tests 1 to 5 live in AnomalyFlagSweepTests+SweepAndDuty.swift; test 6 in
// AnomalyFlagSweepTests+AnomalousFilter.swift.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

@Suite("AnomalyFlagSweep — bit 26 maintenance sweep and anomalousFilter gate (§11.18)")
struct AnomalyFlagSweepTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    // MARK: - Constants

    static let modelID = "test-model-v1"
    static let wing = "Agentic Memory"
    static let room = "test-cohort"

    /// Five near-identical items that form a tight cohesion cluster.
    /// Differences are minimal (one word each) to keep char-4 Jaccard high.
    static let cohortContents: [String] = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout list.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon deployment checklist.",
        "Project Falcon deadline was moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria controls the Falcon rollout checklist.",
    ]

    /// The outlier — completely different topic and vocabulary so char-4 shingle
    /// overlap with the cohort is ≈ 0, driving a large negative z-score.
    static let outlierContent =
        "Banana pudding recipe: vanilla wafers layered with custard and sliced bananas. Refrigerate overnight before serving."

    // MARK: - Estate factory

    /// Open a provisioned estate (GLK schema applied). Returns the kit,
    /// handle; the underlying estate is accessible via kit.estate(for:).
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "anomaly-sweep-tests-\(UUID().uuidString)")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Anomaly Sweep Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: Self.captureNow)
        return (kit, handle)
    }

    /// Capture a single item into the test room and return the resulting drawer.
    func captureInRoom(
        content: String,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date = Self.captureNow
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: Self.room,
            latticeAnchor: LatticeAnchor.udc("000"),
            addedBy: "anomaly-sweep-tests",
            embeddingModelID: Self.modelID
        )
        return try await kit.capture(handle, frame, now: now)
    }
}
