import AriaMCPWire
import Foundation

// MARK: - S4 Fact Row Data

/// One fact row for the S4 fact-search surface (§11.7).
public struct FactSearchRow: Sendable {
    public let factID: String
    public let subject: String
    public let predicate: String
    public let object: String
    /// Source drawer UUID, or nil for a freestanding assertion (renders '-').
    public let sourceDrawerID: String?
    public let filedAt: String

    public init(factID: String, subject: String, predicate: String,
                object: String, sourceDrawerID: String?, filedAt: String) {
        self.factID = factID; self.subject = subject
        self.predicate = predicate; self.object = object
        self.sourceDrawerID = sourceDrawerID; self.filedAt = filedAt
    }
}
