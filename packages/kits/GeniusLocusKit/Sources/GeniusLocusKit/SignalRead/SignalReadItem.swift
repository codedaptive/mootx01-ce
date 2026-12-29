import Foundation
import LocusKit

public struct SignalReadItem: Codable, Sendable, Equatable {
    public let id: String
    public let room: String
    public let content: String
    public let score: Double
    public let container: SignalContainerEvidence?
    public let topic: SignalTopicEvidence?

    public init(id: String, room: String, content: String, score: Double,
                container: SignalContainerEvidence? = nil, topic: SignalTopicEvidence? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.score = score
        self.container = container
        self.topic = topic
    }
}
