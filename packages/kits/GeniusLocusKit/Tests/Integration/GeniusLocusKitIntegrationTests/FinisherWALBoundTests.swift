import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite("Finisher WAL bound")
struct FinisherWALBoundTests {

    private static let now = Date(timeIntervalSince1970: 1_800_000_000)

    @Test("the finisher's rebuild, re-bin, sweep and retrain each have work under the checkpoint bound")
    func finisherDutiesEachHaveWorkUnderTheBound() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("finisher-wal-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await openDrainEstate(root, drawers: 0, rooms: 1,
                                                      embeddingModels: CorpusEnsemble.defaultEnsemble(), now: Self.now)
        let corpus = try #require(await kit.corpusKits[handle])
        try await fileIndexedDrainDrawers(kit, handle, 0..<501, rooms: 1, now: Self.now)
        try #require(try await kit.reindexCorpus(handle: handle, now: Self.now))
        let growth = max(CorpusContentEngine.basisRetrainGrowthFloor,
                         Int((Double(try await corpus.count()) * CorpusContentEngine.basisRetrainGrowthFraction).rounded(.up)))
        try await fileIndexedDrainDrawers(kit, handle, 501..<501 + growth, rooms: 1, now: Self.now.addingTimeInterval(512))
        try #require(try await kit.basisRetrainOwed(for: handle))
        let paid = try await runFinisherStages(kit, handle, root: root, boundPages: 1_000, now: Self.now) {
            for name in ["estate.sqlite-wal", "estate.queue.sqlite-wal"] {
                let size = try FileManager.default.attributesOfItem(
                    atPath: root.appendingPathComponent(name).path)[.size] as? Int64
                #expect(size == 0, "\(name) holds \(String(describing: size)) bytes after the TRUNCATE pre-step")
            }
        }

        #expect(paid.values.allSatisfy { $0 > 0 } && paid.count == 3, "every stage had work: \(paid)")
        try await kit.close(handle)
    }
}
