import Foundation
import AriaMCP
import OSLog
import ServingLib

extension DaemonProvider {

    /// Explicit credential rotation, in this exact order:
    /// durably bump the credential generation → revoke EVERY session (and,
    /// by generation binding, every outstanding lease — a lease is only
    /// consumable when its credential generation is exactly current, so the
    /// bump burns them all) → republish the descriptor ONLY after complete
    /// readiness is re-proven.
    ///
    /// SCOPE: rotation is generation bump + revocation + republication
    /// It does NOT re-mint K_install — the
    /// `KeychainItemAuthority` seam deliberately has no update/delete
    /// primitive, so a root re-mint is structurally impossible here;
    /// post-compromise HKDF derivability of prior rungs is an accepted
    /// posture. Root rotation (under-lock update/delete with a
    /// descriptor+session+lease cascade) is an EXPLICIT DEFERRAL: the seam
    /// has no update/delete primitive until it is added.
    ///
    /// - Returns: The republished descriptor.
    public func rotateCredential() async throws -> FirstPartyDescriptor {
        guard let handle = lockHandle, let layout, let current = activation,
              let root = installationRoot else {
            // Rotation is an operation of the ACTIVE provider; without the
            // lock there is nothing whose credential could rotate.
            throw DaemonProviderError.lockUnavailable
        }
        let proof = handle.proof
        let store = GenerationStore(fileURL: layout.generationsFile)
        guard let stored = try store.load() else {
            throw DaemonProviderError.generationFault(.mismatch)
        }
        // 1. Durable credential bump — the revocation edge.
        var generations = try store.advance(
            to: stored.bumpedCredential(), expecting: stored, lockProof: proof
        )
        // 2. Revoke everything derived under the old credential BEFORE any
        //    republication: sessions actively, leases by generation binding.
        await sessions.revokeAllSessions()
        // 3. Republish only after readiness is RE-PROVEN: a fresh estate
        //    proof and a fresh bind readback, not the stale ones from
        //    activation (openEstate is idempotent readiness proof for a live
        //    estate on this seam).
        let estateProof = try await estate.openEstate()
        let bindProof = try await bind.bindLoopback()
        generations = try store.advance(
            to: generations.bumpedDescriptor(), expecting: generations, lockProof: proof
        )
        let (descriptor, vector) = Self.sealedDescriptor(
            configuration: configuration, root: root,
            estate: estateProof, generations: generations, publishedAt: clock()
        )
        try DescriptorPublisher(descriptorFile: layout.descriptorFile).publish(
            descriptor, vector: vector, lockProof: proof,
            estateReady: estateProof, bind: bindProof,
            authenticator: AuthenticatorReadiness(capabilities: configuration.capabilities)
        )
        self.activation = ProviderActivation(
            eligibility: current.eligibility,
            rootProvenance: current.rootProvenance,
            generations: generations,
            descriptor: descriptor,
            versionVector: vector
        )
        ProviderLog.logger.info("credential rotated; sessions revoked before republication")
        return descriptor
    }
}
