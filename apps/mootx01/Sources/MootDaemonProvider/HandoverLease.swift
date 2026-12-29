import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

// MARK: - The handover lease
//
// The lease is the single-use credential that lets the TARGET provider open
// the estate the SOURCE just closed. It is MACed under a key derived from
// K_install with its own domain string, distinct from every other provider
// MAC domain, so no descriptor, handshake, or session MAC can be presented as
// a lease and vice versa. It expires on an injected clock, binds both shells'
// signing identities, the estate identity and schema, both instance UUIDs,
// all three generations, and a nonce; and it is consumed ATOMICALLY through a
// durable journal whose record is written and fsynced BEFORE the lease
// resolves (journal-first: the one-use record exists before the capability is
// exercised, so a crash between the two burns the lease rather than doubling it).

/// The MACed, expiring, single-use handover lease.
public struct HandoverLease: Sendable, Equatable {

    /// The lease MAC's HKDF domain. Deliberately distinct from
    /// `MOOTX01-DESCRIPTOR-v1`, `MOOTX01-AUTH-v1`,
    /// `MOOTX01-REQUEST-SESSION-v1`, and every other proof/MAC domain.
    /// Bumping it is a contract change and shows up in the
    /// self-report digest.
    public static let leaseDomain = "MOOTX01-HANDOVER-LEASE-v1"

    /// Lease lifetime in seconds. A handover that cannot finish inside two
    /// minutes has stalled; a stalled handover must re-prepare rather than
    /// hold an open credential.
    public static let leaseLifetime: UInt64 = 120

    /// Single-use identity of this lease.
    public let leaseIdentifier: UUID
    /// The estate being handed over.
    public let estateIdentifier: UUID
    /// The estate's schema version at close.
    public let estateSchemaVersion: UInt64
    /// The source provider's instance UUID.
    public let sourceInstance: UUID
    /// The target provider's instance UUID.
    public let targetInstance: UUID
    /// The source shell's signing identity.
    public let sourceIdentity: SigningIdentityDescriptor
    /// The target shell's signing identity.
    public let targetIdentity: SigningIdentityDescriptor
    /// Credential generation at issue.
    public let credentialGeneration: UInt64
    /// Provider generation at issue (already incremented by quiescence).
    public let providerGeneration: UInt64
    /// Descriptor generation at issue.
    public let descriptorGeneration: UInt64
    /// Issue time, epoch seconds, injected clock.
    public let issuedAt: UInt64
    /// Expiry, epoch seconds: `issuedAt + leaseLifetime`.
    public let expiresAt: UInt64
    /// 32 random bytes from injected randomness.
    public let nonce: [UInt8]
    /// HMAC-SHA256 over `macInput()` under the lease key.
    public var leaseMAC: [UInt8]

    public init(
        leaseIdentifier: UUID, estateIdentifier: UUID, estateSchemaVersion: UInt64,
        sourceInstance: UUID, targetInstance: UUID,
        sourceIdentity: SigningIdentityDescriptor, targetIdentity: SigningIdentityDescriptor,
        credentialGeneration: UInt64, providerGeneration: UInt64, descriptorGeneration: UInt64,
        issuedAt: UInt64, expiresAt: UInt64, nonce: [UInt8], leaseMAC: [UInt8]
    ) {
        self.leaseIdentifier = leaseIdentifier
        self.estateIdentifier = estateIdentifier
        self.estateSchemaVersion = estateSchemaVersion
        self.sourceInstance = sourceInstance
        self.targetInstance = targetInstance
        self.sourceIdentity = sourceIdentity
        self.targetIdentity = targetIdentity
        self.credentialGeneration = credentialGeneration
        self.providerGeneration = providerGeneration
        self.descriptorGeneration = descriptorGeneration
        self.issuedAt = issuedAt
        self.expiresAt = expiresAt
        self.nonce = nonce
        self.leaseMAC = leaseMAC
    }

    public static func leaseKey(installationRoot: [UInt8]) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: [UInt8](repeating: 0, count: 32),
            info: Array(leaseDomain.utf8),
            outputByteCount: FirstPartyAuthProtocol.macByteCount
        )
    }

    /// The lease transcript field list, in MAC-input order. Part of the
    /// self-report: two shells that disagree here produce different module
    /// digests, which is the "identical handover transcript format" claim
    /// made checkable.
    public static let transcriptFields: [String] = [
        "leaseIdentifier", "estateIdentifier", "estateSchemaVersion",
        "sourceInstance", "targetInstance", "sourceIdentity", "targetIdentity",
        "credentialGeneration", "providerGeneration", "descriptorGeneration",
        "issuedAt", "expiresAt", "nonce",
    ]
}
