import Foundation

public struct RoomTopicChest: Sendable {
    public let chestID: String; public let score: Double; public let sourceIDs: [String]
    public let strongestTopic: Int
}
