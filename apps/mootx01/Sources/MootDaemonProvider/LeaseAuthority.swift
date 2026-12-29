import Foundation
import AriaMCP
import ServingLib

/// Issues and consumes leases.
public struct LeaseAuthority: Sendable {

    private let journal: LeaseConsumptionJournal
    private let clock: ProviderClock
    private let randomBytes: ProviderRandomness

    public init(
        journal: LeaseConsumptionJournal,
        clock: @escaping ProviderClock,
        randomBytes: @escaping ProviderRandomness
    ) {
        self.journal = journal
        self.clock = clock
        self.randomBytes = randomBytes
    }

    /// Issue a sealed lease binding source, target, estate, and generations.
    ///
    /// The lease identifier and nonce both come from the INJECTED randomness
    /// — an identifier a test cannot pin is an identifier a
    /// test cannot replay on purpose.
    public func issue(
        estate: EstateReadyProof,
        sourceInstance: UUID, targetInstance: UUID,
        sourceIdentity: SigningIdentityDescriptor, targetIdentity: SigningIdentityDescriptor,
        generations: ProviderGenerations,
        installationRoot: [UInt8]
    ) -> HandoverLease {
        let now = clock()
        let identifierBytes = randomBytes(16)
        let lease = HandoverLease(
            leaseIdentifier: Self.uuid(from: identifierBytes),
            estateIdentifier: estate.estateIdentifier,
            estateSchemaVersion: estate.schemaVersion,
            sourceInstance: sourceInstance, targetInstance: targetInstance,
            sourceIdentity: sourceIdentity, targetIdentity: targetIdentity,
            credentialGeneration: generations.credential,
            providerGeneration: generations.provider,
            descriptorGeneration: generations.descriptor,
            issuedAt: now, expiresAt: now + HandoverLease.leaseLifetime,
            nonce: randomBytes(FirstPartyAuthProtocol.nonceByteCount),
            leaseMAC: []
        )
        return lease.sealed(installationRoot: installationRoot)
    }

    /// Build a UUID from 16 injected bytes, tolerating a short injection by
    /// zero-padding (a test seam convenience; production randomness always
    /// yields the requested count).
    private static func uuid(from bytes: [UInt8]) -> UUID {
        var padded = bytes
        if padded.count < 16 { padded += [UInt8](repeating: 0, count: 16 - padded.count) }
        return UUID(uuid: (
            padded[0], padded[1], padded[2], padded[3],
            padded[4], padded[5], padded[6], padded[7],
            padded[8], padded[9], padded[10], padded[11],
            padded[12], padded[13], padded[14], padded[15]
        ))
    }

    /// Consume a lease ATOMICALLY, in this exact order:
    /// MAC → expiry → binding (target identity + instance) → generation
    /// freshness → journal replay check → DURABLE journal record → return.
    ///
    /// The durable record precedes the return, so every crash point either
    /// leaves the lease unconsumed (refusal happened first) or burnt
    /// (recorded, never re-consumable) — there is no interleaving in which it
    /// resolves twice.
    ///
    /// - Throws: `DaemonProviderError.leaseInvalid` naming the failed gate.
    public func consume(
        _ lease: HandoverLease,
        installationRoot: [UInt8],
        asTarget targetIdentity: SigningIdentityDescriptor,
        targetInstance: UUID,
        currentGenerations: ProviderGenerations
    ) throws -> EstateReadyProof {
        // 1. Authenticity before anything else: an unMACed lease's fields
        //    are attacker input and must not steer later gates.
        guard lease.verifyMAC(installationRoot: installationRoot) else {
            throw DaemonProviderError.leaseInvalid(.badMAC)
        }
        // 2. Expiry, on the injected clock.
        guard clock() <= lease.expiresAt else {
            throw DaemonProviderError.leaseInvalid(.expired)
        }
        // 3. Binding: only the named target artifact, as the named instance,
        //    may consume.
        guard lease.targetIdentity == targetIdentity,
              lease.targetInstance == targetInstance else {
            throw DaemonProviderError.leaseInvalid(.bindingMismatch)
        }
        // 4. Generation freshness against the DURABLE store: the credential
        //    generation must be exactly current (a rotation revokes every
        //    outstanding lease), and the provider/descriptor generations must
        //    not be older than what the store already records.
        guard lease.credentialGeneration == currentGenerations.credential,
              lease.providerGeneration >= currentGenerations.provider,
              lease.descriptorGeneration >= currentGenerations.descriptor else {
            throw DaemonProviderError.leaseInvalid(.staleGeneration)
        }
        // 5–6. Replay check and durable burn are one locked operation. Once
        // it returns true, the lease can never resolve again across threads,
        // authority instances, or processes.
        guard try journal.recordConsumptionIfAbsent(lease.leaseIdentifier) else {
            throw DaemonProviderError.leaseInvalid(.consumed)
        }
        // 7. Resolve.
        return EstateReadyProof(
            estateIdentifier: lease.estateIdentifier,
            schemaVersion: lease.estateSchemaVersion
        )
    }
}
