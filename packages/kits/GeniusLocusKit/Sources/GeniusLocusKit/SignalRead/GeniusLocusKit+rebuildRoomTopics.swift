import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

extension GeniusLocusKit {
    public func rebuildRoomTopics(_ handle: EstateHandle, roomID: String, now: Date,
                                  options: RoomTopicBuildOptions = .init()) async throws -> RoomTopicBuildReport {
        try requireMounted(handle, verb: "rebuildRoomTopics")
        let eligible = try await roomTopicEligible(handle, roomID: roomID, maxDocuments: options.maxDocuments)
        let cohort = try await roomTopicDocuments(handle, eligible)
        return try await buildRoomTopics(handle, roomID: roomID, cohort: cohort,
                                         membership: roomTopicMembership(eligible), now: now, options: options)
    }

    /// Build the room's topics from a cohort already read: the cohort is
    /// loaded once per build, and the store's still-current checks re-read
    /// only the room's admitted membership.
    internal func buildRoomTopics(_ handle: EstateHandle, roomID: String, cohort: [RoomTopicDocument],
                                 membership: [String], now: Date,
                                 options: RoomTopicBuildOptions) async throws -> RoomTopicBuildReport {
        guard let corpus = corpusKits[handle] else { throw RoomTopicError.invalidRoomID }
        let resources = await corpus.scopedLSAResources()
        let revision = roomTopicRevision(cohort, roomID: roomID)
        return try await RoomTopicStore(storage: resources.storage, vectorStore: resources.vectorStore)
            .build(roomID: roomID, membershipRevision: revision, cohort: cohort,
                   options: options, now: now, stillCurrent: { [self] in
                let current = try await roomTopicEligible(handle, roomID: roomID,
                                                          maxDocuments: options.maxDocuments)
                return roomTopicMembership(current) == membership
            })
    }
}
