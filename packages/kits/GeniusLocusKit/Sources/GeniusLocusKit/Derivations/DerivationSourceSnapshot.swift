import Foundation

/// State is separate from SourceRevision: unchanged supersession preserves identity.
public struct DerivationSourceSnapshot: Sendable, Equatable {
    public let revision: SourceRevision
    public let text: String
    public let eligible: Bool
    public let authorized: Bool
    public init(revision: SourceRevision, text: String, eligible: Bool = true, authorized: Bool = true) {
        self.revision = revision; self.text = text; self.eligible = eligible; self.authorized = authorized
    }
}
