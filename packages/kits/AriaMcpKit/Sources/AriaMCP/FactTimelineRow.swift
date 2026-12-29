import AriaMCPWire
import Foundation

/// One fact row for the S4 fact-timeline surface (§11.7).
public struct FactTimelineRow: Sendable {
    public let filedAt: String
    /// Lifecycle label: "active", "retired(B)", "retired(C)", "unknown(<raw>)".
    public let lifecycle: String
    public let factID: String
    public let subject: String
    public let predicate: String
    public let object: String
    /// Source drawer UUID, or nil for a freestanding assertion.
    public let sourceDrawerID: String?

    public init(filedAt: String, lifecycle: String, factID: String,
                subject: String, predicate: String, object: String,
                sourceDrawerID: String?) {
        self.filedAt = filedAt; self.lifecycle = lifecycle
        self.factID = factID; self.subject = subject
        self.predicate = predicate; self.object = object
        self.sourceDrawerID = sourceDrawerID
    }
}
