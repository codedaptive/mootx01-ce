import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

/// The provider-issued challenge that licenses ONE grant attempt. Issued only
/// while the migration machine is in `awaitingMigrationGrant`; a single
/// challenge is outstanding at a time, and every envelope is valid only
/// against the exact outstanding challenge (its digest is the MAC salt).
public struct MigrationChallenge: Sendable, Equatable {

    /// Challenge lifetime in seconds. An attended flow that has not produced
    /// a grant within five minutes re-issues rather than holding an open
    /// challenge indefinitely.
    public static let challengeLifetime: UInt64 = 300

    /// The challenge transcript's domain string (distinct from the grant
    /// domain so a challenge digest can never be confused with a grant MAC).
    public static let challengeDomain = "MOOTX01-MIGRATION-CHALLENGE-v1"

    /// This challenge's identity.
    public let challengeIdentifier: UUID
    /// The provider instance that issued it — the only instance that will
    /// consume a grant minted against it.
    public let providerInstance: UUID
    /// The census candidate the grant must target.
    public let candidateClass: EstateCandidateClass
    /// 32 bytes from the provider's injected randomness.
    public let nonce: [UInt8]
    /// Issue time, epoch seconds, injected clock.
    public let issuedAt: UInt64
    /// Expiry, epoch seconds.
    public let expiresAt: UInt64
    /// The provider's CURRENT generations at issue. The minting app copies
    /// these into the envelope, and the challenge digest (the MAC salt)
    /// covers them — so an envelope can only ever verify with the exact
    /// generations the provider challenged with, and a rotation between
    /// challenge and consume burns the grant twice over (salt mismatch AND
    /// the exactly-current credential check).
    public let credentialGeneration: UInt64
    public let providerGeneration: UInt64
    public let descriptorGeneration: UInt64

    public init(
        challengeIdentifier: UUID, providerInstance: UUID,
        candidateClass: EstateCandidateClass, nonce: [UInt8],
        issuedAt: UInt64, expiresAt: UInt64,
        credentialGeneration: UInt64, providerGeneration: UInt64, descriptorGeneration: UInt64
    ) {
        self.challengeIdentifier = challengeIdentifier
        self.providerInstance = providerInstance
        self.candidateClass = candidateClass
        self.nonce = nonce
        self.issuedAt = issuedAt
        self.expiresAt = expiresAt
        self.credentialGeneration = credentialGeneration
        self.providerGeneration = providerGeneration
        self.descriptorGeneration = descriptorGeneration
    }

    public func challengeDigest() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(Self.challengeDomain)
        encoder.appendUUID(challengeIdentifier)
        encoder.appendUUID(providerInstance)
        encoder.appendString(candidateClass.rawValue)
        encoder.appendBytes(nonce)
        encoder.appendUInt64(issuedAt)
        encoder.appendUInt64(expiresAt)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(providerGeneration)
        encoder.appendUInt64(descriptorGeneration)
        return SHA256.hash(encoder.bytes)
    }
}
