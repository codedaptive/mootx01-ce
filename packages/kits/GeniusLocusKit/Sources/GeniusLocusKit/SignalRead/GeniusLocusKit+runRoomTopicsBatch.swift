import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

extension GeniusLocusKit {
    public func runRoomTopicsBatch(_ handle: EstateHandle, limit: Int = 1,
                                   now: Date) async throws -> [String: RoomTopicBuildReport] {
        try requireMounted(handle, verb: "runRoomTopicsBatch")
        guard let corpus = corpusKits[handle] else { return [:] }
        let openGeneration = derivedRebuildGenerations[handle]
        let resources = await corpus.scopedLSAResources()
        let store = RoomTopicStore(storage: resources.storage, vectorStore: resources.vectorStore)
        let options = RoomTopicBuildOptions()
        var reports: [String: RoomTopicBuildReport] = [:]
        var marks: [DutyCensusMark] = []
        var built = 0
        for room in try await dutyOwedScopes(.roomTopics, in: handle, now: now) {
            if built >= max(0, limit) || Task.isCancelled { break }
            if dutyCountGivesWay() {
                marks.append(.batchRan)
                break
            }
            let eligible = try await roomTopicEligible(handle, roomID: room, maxDocuments: options.maxDocuments)
            let cohort = try await roomTopicDocuments(handle, eligible)
            guard cohort.count >= 3, try await store.needsRebuild(roomID: room, currentDocuments: cohort) else {
                guard isStillOpen(handle, since: openGeneration) else {
                    throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
                }
                marks.append(.paid(room))
                continue
            }
            let report = try await buildRoomTopics(handle, roomID: room, cohort: cohort,
                                                   membership: roomTopicMembership(eligible), now: now, options: options)
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            if report.completed {
                marks.append(.paid(room))
                built += 1
            } else {
                marks.append(.refused(room))
            }
            reports[room] = report
        }
        applyDutyCensusMarks(marks, .roomTopics, in: handle)
        return reports
    }
}
