import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

/// Validates and atomically consumes migration grants.
public struct MigrationGrantAuthority: Sendable {

    private let journal: LeaseConsumptionJournal
    private let clock: ProviderClock

    /// - Parameters:
    ///   - journal: The grant consumption journal
    ///     (`ProviderRootLayout.grantJournal`) — the same journal-first
    ///     durable one-use record type the handover lease uses.
    ///   - clock: Injected clock.
    public init(journal: LeaseConsumptionJournal, clock: @escaping ProviderClock) {
        self.journal = journal
        self.clock = clock
    }

    /// Consume a grant ATOMICALLY, in this exact order:
    /// MAC (challenge-derived key) → expiry → binding (instance + candidate +
    /// challenge + bookmark-digest integrity) → credential-generation
    /// exactness → journal replay check → DURABLE journal record → return.
    ///
    /// The durable record precedes the return, so every crash point either
    /// leaves the grant unconsumed (refusal happened first) or burnt
    /// (recorded, never re-consumable). A burnt grant that then fails
    /// downstream requires a FRESH attended grant — never a silent re-mint
    ///
    /// - Throws: `DaemonProviderError.grantInvalid` naming the failed gate.
    public func consume(
        _ envelope: MigrationGrantEnvelope,
        installationRoot: [UInt8],
        challenge: MigrationChallenge,
        currentGenerations: ProviderGenerations
    ) throws -> ConsumedGrant {
        // 1. Authenticity first: an unMACed envelope's fields are attacker
        //    input and must not steer later gates. The challenge-derived key
        //    makes a wrong-challenge envelope fail HERE, as bad-mac.
        guard envelope.verifyMAC(installationRoot: installationRoot, challenge: challenge) else {
            throw DaemonProviderError.grantInvalid(.badMAC)
        }
        // 2. Expiry, on the injected clock (both the envelope's own window
        //    and the challenge's).
        let now = clock()
        guard now <= envelope.expiresAt, now <= challenge.expiresAt else {
            throw DaemonProviderError.grantInvalid(.expired)
        }
        // 3. Binding: only the issuing instance, for the challenged
        //    candidate, against the outstanding challenge. The bookmark bytes
        //    must still match their MAC-bound digest — a swapped payload
        //    refuses even under a valid MAC.
        guard envelope.providerInstance == challenge.providerInstance,
              envelope.candidateClass == challenge.candidateClass,
              envelope.challengeIdentifier == challenge.challengeIdentifier,
              FirstPartyAuthProtocol.constantTimeEquals(
                SHA256.hash(envelope.bookmark),
                envelope.bookmarkDigestSHA256
              )
        else {
            throw DaemonProviderError.grantInvalid(.bindingMismatch)
        }
        // 4. Credential generation must be EXACTLY current: a rotation burns
        //    every outstanding grant (same rule as leases).
        guard envelope.credentialGeneration == currentGenerations.credential else {
            throw DaemonProviderError.grantInvalid(.staleGeneration)
        }
        // 5–6. Replay check and durable burn are one locked operation.
        do {
            guard try journal.recordConsumptionIfAbsent(envelope.grantIdentifier) else {
                throw DaemonProviderError.grantInvalid(.consumed)
            }
        } catch DaemonProviderError.leaseInvalid(.journalUnavailable) {
            throw DaemonProviderError.grantInvalid(.journalUnavailable)
        }
        // 7. Resolve.
        return ConsumedGrant(
            grantIdentifier: envelope.grantIdentifier,
            candidateClass: envelope.candidateClass,
            bookmark: envelope.bookmark,
            escrowMarker: envelope.escrowMarker
        )
    }
}
