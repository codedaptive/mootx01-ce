import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension DatasetHandleTests {
    // MARK: - findDatasetHandles

    @Test("findDatasetHandles returns the created handle by datasetId")
    func findByDatasetId() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        let found = try await estate.findDatasetHandles(datasetId: datasetId)
        #expect(found.count == 1)
        #expect(found.first?.id == drawer.id)
    }

    @Test("findDatasetHandles returns empty for an unknown datasetId")
    func findUnknownDatasetId() async throws {
        let (estate, _) = try await makeEstate()
        // Capture one handle so the estate is non-empty.
        _ = try await captureHandle(estate)
        let found = try await estate.findDatasetHandles(datasetId: UUID())
        #expect(found.isEmpty)
    }

    // MARK: - resolveActiveDatasetHandle

    @Test("resolveActiveDatasetHandle returns the active handle")
    func resolveActive() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        let resolved = try await estate.resolveActiveDatasetHandle(datasetId: datasetId)
        #expect(resolved.id == drawer.id)
    }

    @Test("resolveActiveDatasetHandle throws drawerNotFound for unknown datasetId")
    func resolveNotFound() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            _ = try await estate.resolveActiveDatasetHandle(datasetId: UUID())
        }
    }

    @Test("resolveActiveDatasetHandle throws withdrawnDatasetHandle after withdraw")
    func resolveAfterWithdraw() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        try await estate.withdraw(rowID: drawer.id, reason: "test withdrawal", now: TestInstant.now)
        await #expect(throws: LocusKitError.withdrawnDatasetHandle(datasetId: datasetId)) {
            _ = try await estate.resolveActiveDatasetHandle(datasetId: datasetId)
        }
    }

    // MARK: - drawerById

    @Test("drawerById returns the stored drawer for a known id")
    func drawerByIdFound() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, _) = try await captureHandle(estate)
        let found = try await estate.drawerById(rowID: drawer.id)
        #expect(found?.id == drawer.id)
    }

    @Test("drawerById returns nil for an unknown id")
    func drawerByIdNotFound() async throws {
        let (estate, _) = try await makeEstate()
        let found = try await estate.drawerById(rowID: UUID().uuidString)
        #expect(found == nil)
    }
}
