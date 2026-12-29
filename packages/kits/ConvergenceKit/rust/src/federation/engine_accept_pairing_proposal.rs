use super::*;

impl FederationSyncEngine {
    /// Verify a `PairingProposal` signed by the proposer and produce a
    /// `PairingAcceptance` signed with this engine's Ed25519 key.
    ///
    /// Called by the PROPOSER inside `pair()` via an immutable reference to the
    /// peer. Does NOT register the proposer in the peer's `paired_peers` — that
    /// happens when the peer calls `pair()` on the proposer (symmetric handshake).
    ///
    /// Verifies:
    ///   1. `proposer_signature` is a valid Ed25519 signature over
    ///      `proposal_signing_bytes(proposal)` using `proposal.proposer_public_key`.
    ///   2. `proposal.proposer_public_key` is 32 bytes (a well-formed Ed25519 key).
    ///
    /// Returns `SyncError::AuthenticationFailed` on any verification failure.
    pub fn accept_pairing_proposal(
        &self,
        proposal: &crate::pairing::PairingProposal,
        proposer_signature: &[u8],
    ) -> SyncResult<crate::pairing::PairingAcceptance> {
        use crate::pairing::{PairingAcceptance, proposal_signing_bytes};

        let signing_bytes = proposal_signing_bytes(proposal);

        // Verify proposer's signature using the public key the proposer claimed.
        // SECURITY: this is the proposer's own key embedded in the proposal;
        // trust is established here only enough to verify the key is self-consistent.
        // The proposer's key is registered in the pairing registry when the peer
        // calls pair() on this engine, which performs the same verification in
        // reverse. Neither side trusts the key unconditionally — both sides sign
        // and verify.
        if !verify_signature(proposer_signature, &signing_bytes, &proposal.proposer_public_key) {
            return Err(SyncError::AuthenticationFailed {
                detail: "proposer signature on pairing proposal failed verification".to_string(),
            });
        }

        let accepter_pk = self.identity.public_key_bytes();
        let signature_of_proposal = self.identity.sign(&signing_bytes);

        Ok(PairingAcceptance {
            accepter_public_key: accepter_pk.to_vec(),
            accepted_family: proposal.proposed_family,
            signature_of_proposal: signature_of_proposal.to_vec(),
        })
    }
}
