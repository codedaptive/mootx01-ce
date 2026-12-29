import Foundation

/// What a successful one-use consumption yields: the opaque bookmark bytes
/// (for immediate resolution and nothing else) and the grant's identifiers.
public struct ConsumedGrant: Sendable, Equatable {
    /// The consumed grant's identity (durably burnt).
    public let grantIdentifier: UUID
    /// The candidate class the grant targets.
    public let candidateClass: EstateCandidateClass
    /// The opaque bookmark bytes. The caller resolves them ONCE, immediately,
    /// with `.withoutUI`, and never persists them anywhere else.
    public let bookmark: [UInt8]
    /// Whether a key escrow travels with the grant.
    public let escrowMarker: EscrowMarker

    public init(
        grantIdentifier: UUID, candidateClass: EstateCandidateClass,
        bookmark: [UInt8], escrowMarker: EscrowMarker
    ) {
        self.grantIdentifier = grantIdentifier
        self.candidateClass = candidateClass
        self.bookmark = bookmark
        self.escrowMarker = escrowMarker
    }
}
