import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import SynapseKit
import Testing
@testable import GeniusLocusKit

@Suite("MarkContainerCentroidsDirty committed verbs")
struct MarkContainerCentroidsDirtyTests {
    @Test("committed verbs survive dirty marker rivals and leave repair owed", arguments: DirtyMarkerCase.allCases)
    func committedVerbSurvivesMarkerRivals(_ scenario: DirtyMarkerCase) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "dirty-marker-tests"),
            params: EstateProvisionParams(estateName: "Dirty marker estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: now)
        let estate = try await kit.estate(for: handle)
        let vectors = try #require(await kit.vectorStores[handle])
        let encoder = DirtyMarkerEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        var drawers: [Drawer] = []
        for i in 0..<4 {
            let text = "centroid source \(i) contains enough words for a stored span"
            let drawer = try await kit.capture(handle, CaptureFrame(content: text, channel: .typed,
                room: i == 3 ? "destination" : "origin", latticeAnchor: .udc("000"),
                addedBy: "dirty-marker-tests", embeddingModelID: "dirty-marker-w60",
                sensitivity: .normal, wing: "engineering"), now: now.addingTimeInterval(TimeInterval(i)))
            try await vectors.writeSpanVectors(itemID: drawer.id, modelID: encoder.spec.modelID,
                modelVersion: "1.0", spans: [SpanVectorInput(index: 0, int8: [10, 20], scale: 0.1,
                    startWord: 0, endWord: 8, contentVersion: SpanContentVersion.fnv1a64(text))], filedAt: now)
            drawers.append(drawer)
        }
        try await kit.foldContainerCentroidSources(handle, sourceIDs: drawers.map(\.id), freshlyEncoded: true, now: now)
        _ = try await kit.settleContainerCentroids(handle, now: now)
        #expect(try await !kit.containerCentroidsOwed(handle))
        #expect(drawers[0].state == .active)
        #expect(drawers[0].parentNodeId != drawers[3].parentNodeId)

        await kit.forceCentroidCommitLossesForTests(3)
        // Each of the three lost folds marks once; the clean rival must meet the final mark.
        let rivals: [CentroidDirtyMarkerRival] = scenario == .mutateClean
            ? [.dirty, .dirty, .dirty, .clean] : Array(repeating: .dirty, count: 16)
        await kit.forceCentroidDirtyMarkerRivalsForTests(rivals)
        do {
            switch scenario {
            case .mutateDirty, .mutateClean:
                try await kit.mutate(handle, MutateFrame(rowID: drawers[0].id, kind: .contest), now: now)
            case .withdrawDirty:
                try await kit.withdraw(handle, WithdrawFrame(rowID: drawers[0].id, reason: "obsolete"), now: now)
            case .reanchorDirty:
                try await kit.reanchor(handle, ReanchorFrame(rowID: drawers[0].id, toRoom: "destination", toWing: "engineering"), now: now)
            }
        } catch {
            Issue.record("committed verb must succeed despite lost marker races: \(error)")
        }
        let actual = try #require(try await estate.getDrawers(ids: [drawers[0].id]).first)
        switch scenario {
        case .mutateDirty, .mutateClean:
            #expect(actual.state == .contested)
        case .withdrawDirty:
            #expect(actual.state == .withdrawn)
        case .reanchorDirty:
            #expect(actual.parentNodeId == drawers[3].parentNodeId)
        }
        #expect(try await kit.containerCentroidsOwed(handle), "the estate owes a centroid rebuild")
    }
}
