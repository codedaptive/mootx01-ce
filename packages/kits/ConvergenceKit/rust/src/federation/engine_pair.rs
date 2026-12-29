use super::*;

impl FederationSyncEngine {
    /// Signed Ed25519 pairing handshake.
    ///
    /// Produces a `PairingProposal` signed with the caller's Ed25519 key,
    /// calls `peer.accept_pairing_proposal` to obtain a `PairingAcceptance`
    /// signed with the peer's key, then verifies:
    ///   1. The accepter's signature over the proposal signing bytes is valid
    ///      against the peer's registered public key.
    ///   2. The accepted family in the acceptance matches the proposed family.
    ///
    /// On success, first persists the peer to `_fed_peers` (when the engine is
    /// enabled and holds storage), then registers it in
    /// `self.state.paired_peers` and emits `PeerConnected`. Without storage the
    /// peer is registered in memory only. After pairing, `push` routes
    /// envelopes to this peer.
    ///
    /// SYMMETRIC: both sides must call `pair` on each other. Each call registers
    /// the other peer on the CALLER'S side; it does NOT mutate the peer argument.
    ///
    /// SECURITY: a verification failure → `SyncError::AuthenticationFailed`.
    /// A failed `_fed_peers` write → `SyncError::TransportFailure`. In either
    /// case nothing is registered and no `PeerConnected` is emitted.
    pub fn pair(
        &mut self,
        peer: &FederationSyncEngine,
        family: crate::pairing::HyperplaneFamilySpec,
    ) -> SyncResult<()> {
        use crate::pairing::{PairingProposal, proposal_signing_bytes};

        let mut nonce = [0u8; 16];
        rand_core::Rng::fill_bytes(&mut UnwrapErr(SysRng), &mut nonce);

        let proposer_pk = self.identity.public_key_bytes();
        let proposal = PairingProposal {
            proposer_public_key: proposer_pk.to_vec(),
            proposed_family: family,
            nonce: nonce.to_vec(),
        };
        let signing_bytes = proposal_signing_bytes(&proposal);
        let proposer_sig = self.identity.sign(&signing_bytes);

        // Ask the peer to verify and accept the proposal (immutable call; peer
        // does not mutate its own peer list — that happens when peer calls pair()).
        let acceptance = peer.accept_pairing_proposal(&proposal, &proposer_sig)?;

        // Verify: acceptance claims it is from the peer we addressed.
        let expected_pk = peer.identity.public_key_bytes();
        if acceptance.accepter_public_key != expected_pk.as_slice() {
            return Err(SyncError::AuthenticationFailed {
                detail: "acceptance public key does not match addressed peer".to_string(),
            });
        }

        // Verify: accepted family matches the proposed family.
        if acceptance.accepted_family != family {
            return Err(SyncError::AuthenticationFailed {
                detail: "accepted family in acceptance does not match proposed family".to_string(),
            });
        }

        // Verify: accepter's signature over the same proposal signing bytes.
        if !verify_signature(&acceptance.signature_of_proposal, &signing_bytes, &expected_pk) {
            return Err(SyncError::AuthenticationFailed {
                detail: "accepter signature on proposal bytes failed verification".to_string(),
            });
        }

        // All checks passed. Persist to _fed_peers first, so pairing survives
        // estate reopen; a failed write fails the pairing before anything is
        // registered or announced (matches Swift `verifyAndRegisterAcceptance`).
        if let Some(ref storage) = self.state.storage {
            write_peer(&storage.row_store(), &expected_pk, family).map_err(|e| {
                SyncError::TransportFailure {
                    detail: format!("pair: persist _fed_peers: {}", e),
                }
            })?;
        }

        // Register the peer on the caller's side.
        self.state.paired_peers.push(PairedPeer {
            public_key: expected_pk,
            family,
        });

        self.emit(SyncEvent::PeerConnected {
            identity: format!("{:?}", &expected_pk[..8]),
        });
        Ok(())
    }
}
