// FederationStateActor+Pairing.swift
//
// FederationStateActor's signed pairing handshake, both legs.

import Foundation
import Crypto
import ConvergenceKit

extension FederationStateActor {
    /// Proposer side of the signed pairing handshake: sign a proposal with a
    /// fresh 16-byte random nonce, call `acceptProposal` on the peer actor
    /// directly (in-process pairing), then verify and register the acceptance.
    func pair(with peerActor: FederationStateActor, family: HyperplaneFamilySpec) async throws {
        let nonce = SymmetricKey(size: .bits128).withUnsafeBytes { Data($0) }
        let proposal = PairingProposal(
            proposerPublicKey: localIdentity.publicKey,
            proposedFamily: family,
            nonce: nonce
        )
        let sigBytes = proposalSigningBytes(proposal)
        let proposerSig = try localIdentity.sign(sigBytes)

        let acceptance = try await peerActor.acceptProposal(proposal, proposerSignature: proposerSig)
        try await verifyAndRegisterAcceptance(acceptance, for: family, proposalBytes: sigBytes)
    }

    /// Proposer-side acceptance check and peer registration, separate from
    /// `pair(with:family:)` so tests can inject a misbehaving acceptance.
    ///
    /// Checks the echoed family first, then the accepter's signature. Either
    /// failure throws `SyncError.authenticationFailed` and registers nothing.
    func verifyAndRegisterAcceptance(
        _ acceptance: PairingAcceptance,
        for family: HyperplaneFamilySpec,
        proposalBytes sigBytes: Data
    ) async throws {
        guard acceptance.acceptedFamily == family else {
            throw SyncError.authenticationFailed(
                detail: "accepter echoed a different family spec")
        }
        guard FederationSignature.verify(
            acceptance.signatureOfProposal,
            of: sigBytes,
            by: acceptance.accepterPublicKey
        ) else {
            throw SyncError.authenticationFailed(
                detail: "accepter signature verification failed")
        }

        let peerPubKey = acceptance.accepterPublicKey
        if let storage {
            try await persistPeer(publicKey: peerPubKey, family: family, storage: storage)
        }
        peers.append(PairedPeer(publicKey: peerPubKey, family: family))
        emit(.peerConnected(identity: peerPubKey.base64EncodedString()))
    }

    /// Accepter side of the signed pairing handshake: verify the proposer's
    /// signature over `proposalSigningBytes(proposal)`, sign the same bytes,
    /// persist the proposer to `_fed_peers`, and return the acceptance. A bad
    /// signature throws `SyncError.authenticationFailed`.
    func acceptProposal(
        _ proposal: PairingProposal,
        proposerSignature: Data
    ) async throws -> PairingAcceptance {
        let sigBytes = proposalSigningBytes(proposal)
        guard FederationSignature.verify(
            proposerSignature,
            of: sigBytes,
            by: proposal.proposerPublicKey
        ) else {
            throw SyncError.authenticationFailed(
                detail: "proposer signature verification failed")
        }

        // Signing the same bytes binds the acceptance to this proposal's nonce.
        let accepterSig = try localIdentity.sign(sigBytes)

        let proposerPubKey = proposal.proposerPublicKey
        let family = proposal.proposedFamily
        if let storage {
            try await persistPeer(publicKey: proposerPubKey, family: family, storage: storage)
        }
        peers.append(PairedPeer(publicKey: proposerPubKey, family: family))
        emit(.peerConnected(identity: proposerPubKey.base64EncodedString()))

        return PairingAcceptance(
            accepterPublicKey: localIdentity.publicKey,
            acceptedFamily: family,
            signatureOfProposal: accepterSig
        )
    }
}
