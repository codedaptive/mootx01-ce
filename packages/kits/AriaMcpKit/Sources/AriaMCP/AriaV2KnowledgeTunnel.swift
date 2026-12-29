import Foundation

public struct AriaV2KnowledgeTunnel: Sendable, Equatable {
    public let tunnelID: UUID
    public let fromID: UUID?
    public let toID: UUID?
    public let kind: String
    /// Where this edge sits on the review ladder: `active`, `proposed`,
    /// `superseded` or `withdrawn`.
    ///
    /// Without it a caller cannot tell a user-confirmed link from an
    /// unreviewed machine inference — the dreaming daemon and the
    /// contradiction hunt both file `.proposed` edges on a timer, and an AI
    /// reading connections would otherwise treat a guess as an established
    /// fact.
    public let lifecycle: String
}
