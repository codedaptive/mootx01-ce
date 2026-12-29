import Foundation

extension RoomTopicStore {
    public func membershipNeedsRebuild(roomID: String, membership: [RoomTopicMembershipRow]) async throws -> Bool {
        let model = try Self.modelID(roomID: roomID)
        guard let (stored, _) = try await load(model, try await serving(model)) else { return membership.count >= 3 }
        return topicBasisNeedsRebuild(stored.members, live: membership.map {
            .init(id: $0.id, chestID: $0.chestID, revision: nil, digest: nil, state: $0.rawState, tier: $0.rawSensitivity)
        })
    }
}
