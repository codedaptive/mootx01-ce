import Foundation
import LocusKit

public struct AriaV2KnowledgeFact: Sendable, Equatable {
    public let factID: UUID
    public let subject: String
    public let predicate: String
    public let object: String
    /// Source-less facts are valid LocusKit records. The frozen output schema
    /// currently requires a UUID, so callers must retain this distinction until
    /// that schema is reconciled instead of minting a sentinel UUID.
    public let sourceMemoryID: UUID?
    public let eventTime: Date
    public let state: String
    /// Current source context, loaded at read time rather than copied at extraction.
    public let sourceState: String?
    public let sourceFiledAt: Date?
    public let sourceEventTime: Date?
    public let sourceSupersededBy: [UUID]?
    public let evidenceQuote: String?
    public let canonicalValue: KGFactCanonicalValue?
    /// The fact's review state (contract 2.0.0 C17), from `KGFact.isProvisional`.
    /// A wire projection field, not stored state: the fact keeps it as a bitmap bit.
    public let provisional: Bool

    public init(factID: UUID, subject: String, predicate: String, object: String,
                sourceMemoryID: UUID?, eventTime: Date, state: String,
                sourceState: String? = nil, sourceFiledAt: Date? = nil,
                sourceEventTime: Date? = nil, sourceSupersededBy: [UUID]? = nil,
                evidenceQuote: String? = nil, canonicalValue: KGFactCanonicalValue? = nil,
                provisional: Bool = false) {
        self.factID = factID; self.subject = subject; self.predicate = predicate
        self.object = object; self.sourceMemoryID = sourceMemoryID
        self.eventTime = eventTime; self.state = state
        self.sourceState = sourceState; self.sourceFiledAt = sourceFiledAt
        self.sourceEventTime = sourceEventTime; self.sourceSupersededBy = sourceSupersededBy
        self.evidenceQuote = evidenceQuote; self.canonicalValue = canonicalValue
        self.provisional = provisional
    }
}
