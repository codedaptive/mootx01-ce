import Foundation
import AriaMCP
import OSLog

extension DaemonProvider {

    /// Run the full ordered activation pipeline.
    ///
    /// - Returns: The activation record.
    /// - Throws: The first gate's refusal. A refusal BEFORE the lock has
    ///   performed zero side effects; a loser AT the lock has invoked zero
    ///   Keychain/estate/bind/publish callbacks.
    public func activate() async throws -> ProviderActivation {
        // 0. construction refusal, enforced at the earliest
        //    zero-side-effect point: a PRODUCTION Keychain authority may
        //    never be composed with a proof context. (The mint site in
        //    InstallationRootAuthority additionally re-judges the lock's
        //    layout — defense in depth, both fail-closed.)
        if keychain is ProductionCredentialAuthority, configuration.proofContext != nil {
            throw DaemonProviderError.keychainFatal(.proofContextRefused)
        }
        // 1. Eligibility — the first judgment, before any side effect. The
        //    four ineligible classes exit here.
        let identity = try readback.processIdentity()
        let eligibility = try ProviderEligibilityJudge.judge(identity)

        // 2. Root resolution through the injected resolver only,
        //    then hygiene on the directory that will hold lock and state.
        let layout = try ProviderRootLayout.resolve(
            resolver: resolver,
            groupIdentifier: eligibility.appGroupIdentifier,
            proofContext: configuration.proofContext
        )
        try SecureFiles.ensureProviderDirectory(layout.providerDirectory)

        // 3. THE RACE GATE. A loser throws here having invoked zero
        //    Keychain/estate/bind/publish callbacks — everything below this
        //    line runs only while the exclusive lock is held.
        let handle = try ProviderLock.acquire(at: layout.lockFile, context: layout.context)
        do {
            let proof = handle.proof

            // 4. K_install: read, or mint under the licensed conditions.
            let rootAuthority = InstallationRootAuthority(
                keychain: keychain, eligibility: eligibility, randomBytes: randomBytes
            )
            let root = try rootAuthority.ensureRoot(lockProof: proof)

            // 5. Durable generations: first activation initializes; every
            //    later activation bumps the provider generation.
            let store = GenerationStore(fileURL: layout.generationsFile)
            var generations: ProviderGenerations
            if let existing = try store.load() {
                generations = try store.advance(
                    to: existing.bumpedProvider(), expecting: existing, lockProof: proof
                )
            } else {
                generations = try store.initialize(lockProof: proof)
            }

            // 6. Estate open through the injected authority. No production
            //    conformer exists in this module (frozen package graph), so
            //    this seam is exercised by fakes and the ordering is proven.
            let estateProof = try await estate.openEstate()

            // 7. Bind, then read the bound address back; the exact-bind
            //    precondition consumes this proof.
            let bindProof = try await bind.bindLoopback()

            // 8. Publish: bump the descriptor generation durably FIRST, so a
            //    crash between bump and publish costs a number, never a
            //    replayable descriptor; then seal and atomically publish.
            generations = try store.advance(
                to: generations.bumpedDescriptor(), expecting: generations, lockProof: proof
            )
            let (descriptor, vector) = Self.sealedDescriptor(
                configuration: configuration, root: root.bytes,
                estate: estateProof, generations: generations, publishedAt: clock()
            )
            let publisher = DescriptorPublisher(descriptorFile: layout.descriptorFile)
            try publisher.publish(
                descriptor, vector: vector, lockProof: proof,
                estateReady: estateProof, bind: bindProof,
                authenticator: AuthenticatorReadiness(capabilities: configuration.capabilities)
            )

            let activation = ProviderActivation(
                eligibility: eligibility,
                rootProvenance: root.provenance,
                generations: generations,
                descriptor: descriptor,
                versionVector: vector
            )
            self.lockHandle = handle
            self.activation = activation
            self.layout = layout
            self.installationRoot = root.bytes
            // Classification only — never a path, key, account, or root byte.
            ProviderLog.logger.info(
                "provider activated; root=\(root.provenance.rawValue, privacy: .public)"
            )
            return activation
        } catch {
            // Failure after the lock: release before propagating so a failed
            // activation never wedges the machine.
            handle.release()
            throw error
        }
    }
}
