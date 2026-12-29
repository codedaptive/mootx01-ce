import Foundation

// MARK: - The attended one-use migration grant
//
// The grant is how the signed legacy Pro app hands the provider access to the
// sandboxed default estate it alone can reach — WITHOUT path ever becoming
// authority. The app derives the known legacy default URL inside its own
// container, creates URL bookmark data with `options: []` exactly (no
// security-scoped option, no startAccessingSecurityScopedResource), and
// carries the opaque bytes in an envelope that is:
//
//   - PROVENANCE-AUTHENTICATED: the MAC key is
//     HKDF-SHA256(K_install, salt: SHA-256(challenge transcript),
//     info: "MOOTX01-MIGRATION-GRANT-v1"). Possession of K_install proves
//     team-group membership (the app reads it via the READ-ONLY
//     DataProtectionKeychainRootProvider); the challenge salt binds the
//     envelope to ONE outstanding provider challenge. A nonce never
//     authenticates anything by itself.
//   - ONE-USE: consumed through the same journal-first durable
//     record as handover leases — the record is fsynced BEFORE the bookmark
//     resolves into any capability, so a crash between record and resolution
//     burns the grant rather than doubling it. No argv or CLI flag can
//     delete a consumption record; cleanup happens only inside the
//     migration state machine after committed success or terminal abort.
//   - CONTAINED: bookmark bytes exist ONLY inside the envelope file
//     in the App Group. They never appear in logs, receipts (digest only),
//     the descriptor, UserDefaults, the estate, diagnostics, or crash text,
//     and the envelope is size-capped BEFORE any resolution.

/// The MACed, expiring, single-use attended migration grant envelope.
public struct MigrationGrantEnvelope: Sendable, Equatable {

    /// The grant MAC's HKDF domain. Distinct from every other
    /// provider MAC domain, including the handover-lease domain; part of
    /// the self-report digest.
    public static let grantDomain = "MOOTX01-MIGRATION-GRANT-v1"

    /// Grant lifetime in seconds — the attended window between the app
    /// minting the envelope and the provider consuming it.
    public static let grantLifetime: UInt64 = 300

    /// Envelope byte cap, enforced BEFORE resolution.
    public static let maxEnvelopeBytes = 16384

    /// Single-use identity of this grant.
    public let grantIdentifier: UUID
    /// The provider instance this grant is bound to.
    public let providerInstance: UUID
    /// The census candidate class this grant targets.
    public let candidateClass: EstateCandidateClass
    /// The outstanding challenge this grant answers.
    public let challengeIdentifier: UUID
    /// Credential generation at mint — must be EXACTLY current at consume.
    public let credentialGeneration: UInt64
    /// Provider generation at mint.
    public let providerGeneration: UInt64
    /// Descriptor generation at mint.
    public let descriptorGeneration: UInt64
    /// Mint time, epoch seconds.
    public let issuedAt: UInt64
    /// Expiry, epoch seconds.
    public let expiresAt: UInt64
    /// SHA-256 of the bookmark bytes — bound into the MAC so the carried
    /// bytes cannot be substituted without failing verification.
    public let bookmarkDigestSHA256: [UInt8]
    /// The opaque bookmark bytes (`bookmarkData(options: [])` exactly).
    /// Mutable only so adversarial tests can produce malformed envelopes;
    /// any mutation breaks the digest binding and refuses.
    public var bookmark: [UInt8]
    /// Whether a key escrow travels with this grant.
    public let escrowMarker: EscrowMarker
    /// HMAC-SHA256 over `macInput` under the challenge-derived grant key.
    public var grantMAC: [UInt8]

    public init(
        grantIdentifier: UUID, providerInstance: UUID,
        candidateClass: EstateCandidateClass, challengeIdentifier: UUID,
        credentialGeneration: UInt64, providerGeneration: UInt64, descriptorGeneration: UInt64,
        issuedAt: UInt64, expiresAt: UInt64,
        bookmarkDigestSHA256: [UInt8], bookmark: [UInt8],
        escrowMarker: EscrowMarker, grantMAC: [UInt8]
    ) {
        self.grantIdentifier = grantIdentifier
        self.providerInstance = providerInstance
        self.candidateClass = candidateClass
        self.challengeIdentifier = challengeIdentifier
        self.credentialGeneration = credentialGeneration
        self.providerGeneration = providerGeneration
        self.descriptorGeneration = descriptorGeneration
        self.issuedAt = issuedAt
        self.expiresAt = expiresAt
        self.bookmarkDigestSHA256 = bookmarkDigestSHA256
        self.bookmark = bookmark
        self.escrowMarker = escrowMarker
        self.grantMAC = grantMAC
    }
}
