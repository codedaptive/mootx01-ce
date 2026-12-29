import Foundation

public struct CommunityRecoveryChoice: Sendable, Equatable, Identifiable {
    public let id: String
    public let title: String
    public let consequence: String
    public let isDestructive: Bool

    public init(id: String, title: String, consequence: String, isDestructive: Bool) {
        self.id = id
        self.title = title
        self.consequence = consequence
        self.isDestructive = isDestructive
    }
}
