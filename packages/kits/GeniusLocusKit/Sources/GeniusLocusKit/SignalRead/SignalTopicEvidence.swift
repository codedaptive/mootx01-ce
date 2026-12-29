import Foundation
import LocusKit

public struct SignalTopicEvidence: Codable, Sendable, Equatable {
    public let labels: [String]
    public let topicSpace: String
    public let memberSourceIDs: [String]
    public init(labels: [String], topicSpace: String, memberSourceIDs: [String]) {
        self.labels = labels; self.topicSpace = topicSpace; self.memberSourceIDs = memberSourceIDs
    }
}
