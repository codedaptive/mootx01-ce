import Foundation

public struct ScopedBuildRequest: Sendable {
    public let wingID: String
    public let membershipRevision: String
    public let maxDocuments: Int
    public let now: Date
    public init(wingID: String, membershipRevision: String, maxDocuments: Int, now: Date) {
        self.wingID = wingID; self.membershipRevision = membershipRevision
        self.maxDocuments = maxDocuments; self.now = now
    }
}
