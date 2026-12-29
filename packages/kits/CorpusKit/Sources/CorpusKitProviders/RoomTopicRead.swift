import Foundation

public struct RoomTopicRead: Sendable {
    public let generation: String; public let modelID: String; public let rank: Int
    public let topics: [RoomTopicLabel]; public let chests: [RoomTopicChest]
}
