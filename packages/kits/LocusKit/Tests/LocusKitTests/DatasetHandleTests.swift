import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

// MARK: - DatasetHandleTests

/// Tests for the dataset handle creation seam.
///
/// Coverage:
///   - `DatasetHandleContent` encode/decode roundtrip + JSON key names
///   - `captureDatasetHandle` bitmap and payload fields
///   - `findDatasetHandles` by datasetId
///   - `resolveActiveDatasetHandle` — active, not-found, and withdrawn paths
///   - Belief lifecycle (contest → resolve → supersede) on dataset-kind drawers
@Suite("DatasetHandleTests", .scratchDirectory)
struct DatasetHandleTests {

    // MARK: - Fixture helpers

    func makeEstate() async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-dataset-handle-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        return (estate, path)
    }

    /// Create a dataset handle in `estate` with a fresh `datasetId`.
    func captureHandle(
        _ estate: Estate,
        datasetId: UUID = UUID()
    ) async throws -> (Drawer, UUID) {
        let columns: [DatasetColumnSummary] = [
            DatasetColumnSummary(name: "user_id", dataType: "INTEGER"),
            DatasetColumnSummary(name: "label",   dataType: "TEXT"),
        ]
        let drawer = try await estate.captureDatasetHandle(
            datasetId:         datasetId,
            columns:           columns,
            rowCount:          42,
            sourceDescription: "test fixture CSV",
            room:              "test-room",
            addedBy:           "test-agent",
            sensitivity:       .normal,
            latticeAnchor:     LatticeAnchor(udcCode: "004"),
            now:               TestInstant.now
        )
        return (drawer, datasetId)
    }
}
