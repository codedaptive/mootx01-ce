import Foundation

public struct RoomTopicMembershipRow: Sendable, Equatable {
    public let id: String
    public let chestID: String
    public let rawState: Int64
    public let rawSensitivity: Int64
    public init(id: String, chestID: String, rawState: Int64, rawSensitivity: Int64) {
        self.id = id; self.chestID = chestID; self.rawState = rawState; self.rawSensitivity = rawSensitivity
    }
}
