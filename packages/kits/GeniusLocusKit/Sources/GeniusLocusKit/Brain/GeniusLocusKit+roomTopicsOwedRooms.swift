import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    func roomTopicsOwedRooms(_ handle: EstateHandle) async throws -> [String]? {
        guard let corpus = corpusKits[handle] else { return [] }
        let resources = await corpus.scopedLSAResources()
        let store = RoomTopicStore(storage: resources.storage, vectorStore: resources.vectorStore)
        var owed: [String] = []
        for room in try await roomTopicRooms(handle) {
            if dutyCountGivesWay() { return nil }
            let cohort = try await roomTopicCohort(handle, roomID: room.id, maxDocuments: 10_000_000)
            guard cohort.count >= 3 else { continue }
            if try await store.needsRebuild(roomID: room.id, currentDocuments: cohort) {
                owed.append(room.id)
            }
        }
        return owed.sorted()
    }
}
