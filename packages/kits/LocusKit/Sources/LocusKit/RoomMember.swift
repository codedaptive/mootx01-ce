import Foundation

public struct RoomMember: Sendable, Equatable {
    public let drawerId: String
    public let chestId: String
    public let state: Int64
    public let tier: Int64
    public init(drawerId: String, chestId: String, state: Int64, tier: Int64) {
        self.drawerId = drawerId; self.chestId = chestId; self.state = state; self.tier = tier
    }
}
