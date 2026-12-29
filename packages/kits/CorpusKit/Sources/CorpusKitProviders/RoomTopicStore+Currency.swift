import CorpusKit
import Foundation
import PersistenceKit
import SubstrateML
import SynapseKit

extension RoomTopicStore {
    public func isCurrent(roomID: String, membershipRevision: String) async throws -> Bool {
        let model = try Self.modelID(roomID: roomID)
        let epoch = try await serving(model)
        return try await load(model, epoch)?.0.membershipRevision == membershipRevision
    }
    public func needsRebuild(roomID: String, currentDocuments: [RoomTopicDocument]) async throws -> Bool {
        let model = try Self.modelID(roomID: roomID)
        let epoch = try await serving(model)
        guard let (old, _) = try await load(model, epoch) else { return currentDocuments.count >= 3 }
        return topicBasisNeedsRebuild(old.members, live: currentDocuments.map {
            .init(id: $0.id, chestID: $0.chestID, revision: $0.revision, digest: $0.digest,
                  state: $0.rawState, tier: $0.rawSensitivity)
        })
    }

    public func owedRooms(_ rooms: [String: String]) async throws -> [String] {
        var owed: [String] = []
        for (room, revision) in rooms {
            let current = try await isCurrent(roomID: room, membershipRevision: revision)
            if !current { owed.append(room) }
        }
        return owed.sorted()
    }
}
