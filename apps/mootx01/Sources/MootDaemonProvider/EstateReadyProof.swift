import Foundation

// MARK: - Proof records
//
// The provider trusts nothing it did not verify. Each proof record
// (EstateReadyProof, BindProof, AuthenticatorReadiness) is a
// PROOF handed across a seam: it can only be produced by the authority that
// performed the underlying act, and the publisher re-judges its content
// rather than its existence.

/// Proof that an injected estate authority opened (or reports ready) the
/// estate the descriptor will describe. Carries identifiers only — never a
/// path or key.
public struct EstateReadyProof: Sendable, Equatable {
    /// The estate's identity.
    public let estateIdentifier: UUID
    /// The estate's schema version, bound into handover leases.
    public let schemaVersion: UInt64

    public init(estateIdentifier: UUID, schemaVersion: UInt64) {
        self.estateIdentifier = estateIdentifier
        self.schemaVersion = schemaVersion
    }
}
