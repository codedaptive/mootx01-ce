import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension DatasetHandleTests {
    // MARK: - Belief lifecycle on dataset-kind drawers

    @Test("contest transitions dataset handle to .contested (still cluster A)")
    func beliefContest() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        // .contested is cluster A — handle is still resolvable.
        let resolved = try await estate.resolveActiveDatasetHandle(datasetId: datasetId)
        #expect(resolved.state == .contested)
    }

    @Test("resolve-contest transitions dataset handle back to .active")
    func beliefResolveContest() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        try await estate.mutate(rowID: drawer.id, kind: .resolve, now: TestInstant.now)
        let resolved = try await estate.resolveActiveDatasetHandle(datasetId: datasetId)
        #expect(resolved.state == .active)
    }

    @Test("supersede transitions dataset handle to cluster B; resolve throws")
    func beliefSupersede() async throws {
        let (estate, _) = try await makeEstate()
        let (drawer, datasetId) = try await captureHandle(estate)
        try await estate.mutate(rowID: drawer.id, kind: .supersede, now: TestInstant.now)
        await #expect(throws: LocusKitError.withdrawnDatasetHandle(datasetId: datasetId)) {
            _ = try await estate.resolveActiveDatasetHandle(datasetId: datasetId)
        }
    }
}
