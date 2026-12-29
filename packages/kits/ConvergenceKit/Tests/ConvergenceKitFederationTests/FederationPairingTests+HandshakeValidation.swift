// FederationPairingTests: the pairing handshake rejects a wrong signature or a mismatched family.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit

extension FederationPairingTests {
    /// The accepter rejects a proposal whose signature was produced by the WRONG key
    /// (i.e., the claimed proposerPublicKey does not match the actual signer).
    ///
    /// Verifies the `FederationSyncEngine.acceptPairingProposal` path throws
    /// `SyncError.authenticationFailed` on an invalid signature.
    @Test("acceptPairingProposal rejects proposal signed by wrong key (tamperedProposalRejected)")
    func tamperedProposalRejected() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()

        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)

        // Build a proposal claiming A's public key, but sign it with an attacker's key.
        let attackerIdentity = LocalIdentity()
        let aPubKey = await engineA.identity.publicKey
        let family = HyperplaneFamilySpec(seed: 0xBAD_CAFE)
        let nonce = Data([0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                          0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F])
        let proposal = PairingProposal(proposerPublicKey: aPubKey, proposedFamily: family, nonce: nonce)
        // Sign with ATTACKER'S key instead of A's key.
        let sigBytes = proposalSigningBytes(proposal)
        let wrongSig = try attackerIdentity.sign(sigBytes)

        // The accepter must reject: wrong signature for the claimed public key.
        do {
            _ = try await engineB.acceptPairingProposal(proposal, proposerSignature: wrongSig)
            Issue.record("acceptPairingProposal must throw authenticationFailed for a tampered proposal")
        } catch SyncError.authenticationFailed {
            // Expected — tampered proposal correctly rejected.
        }

        try await engineA.disable()
        try await engineB.disable()
    }

    /// Proposer-side family-mismatch guard: if a misbehaving accepter echoes back a
    /// different family spec, `pair()` must throw `authenticationFailed` before
    /// registering the peer. The guard is in `FederationStateActor.verifyAndRegisterAcceptance`.
    ///
    /// Injection shape: build a `PairingProposal` for family F1, have B sign the
    /// canonical proposal bytes with its real key (valid sig), then swap the
    /// `acceptedFamily` to F2. The sig check passes (sig is over proposal bytes,
    /// not the family field); only the family guard fires. This isolates guard 1
    /// from guard 2, confirming the check order and error type.
    ///
    /// Post-condition: no peer is registered on engine A (`stateActor.peers` empty).
    @Test("family mismatch in PairingAcceptance is caught by proposer-side check")
    func familyMismatchRejected() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()

        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)

        let intendedFamily = HyperplaneFamilySpec(seed: 0xF1F1_F1F1)
        let wrongFamily    = HyperplaneFamilySpec(seed: 0xF2F2_F2F2)

        // Retrieve both identities. A builds the proposal; B provides its real key.
        let aIdentity = await engineA.identity
        let bIdentity = await engineB.identity

        // Build the canonical proposal bytes the same way pair() would internally.
        // Deterministic nonce — reproducible across test runs.
        let nonce = Data([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x11, 0x22,
                          0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0x00])
        let proposal = PairingProposal(
            proposerPublicKey: aIdentity.publicKey,
            proposedFamily: intendedFamily,
            nonce: nonce
        )
        let sigBytes = proposalSigningBytes(proposal)

        // B signs the canonical proposal bytes with its real key.
        // This is the same sig a well-behaved accepter would return — valid over
        // the proposal bytes, independent of what acceptedFamily we put in the struct.
        let bRealSig = try bIdentity.sign(sigBytes)

        // Tampered acceptance: B's real key + real sig, but wrong family.
        // Simulates a misbehaving accepter that lies about the family it accepted.
        // Guard 1 in verifyAndRegisterAcceptance (acceptedFamily == family) fires first;
        // the sig check (guard 2) would pass but is never reached.
        let tamperedAcceptance = PairingAcceptance(
            accepterPublicKey: bIdentity.publicKey,
            acceptedFamily: wrongFamily,   // ← mismatch against intendedFamily
            signatureOfProposal: bRealSig  // valid sig so guard 2 does not interfere
        )

        // Exercise the real proposer-side guard path via verifyAndRegisterAcceptance.
        // This is the body that pair(with:family:) calls after receiving the acceptance.
        do {
            try await engineA.stateActor.verifyAndRegisterAcceptance(
                tamperedAcceptance,
                for: intendedFamily,
                proposalBytes: sigBytes
            )
            Issue.record("verifyAndRegisterAcceptance must throw authenticationFailed for family-mismatch acceptance")
        } catch SyncError.authenticationFailed {
            // Expected — misbehaving accepter correctly rejected by guard 1.
        }

        // No peer must be registered: guard fires before peers.append.
        let peersA = await engineA.stateActor.peers
        #expect(peersA.isEmpty, "proposer must not register a peer when family mismatch is caught")

        try await engineA.disable()
        try await engineB.disable()
    }
}
