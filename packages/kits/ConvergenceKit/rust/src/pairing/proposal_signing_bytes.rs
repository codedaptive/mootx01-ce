use super::pairing_proposal::PairingProposal;

/// Canonical byte encoding of a PairingProposal for signing.
/// Both peers MUST produce the same bytes; ordering and width
/// are explicit here.
pub fn proposal_signing_bytes(proposal: &PairingProposal) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(
        proposal.proposer_public_key.len() + 8 + 4 + proposal.nonce.len(),
    );
    bytes.extend_from_slice(&proposal.proposer_public_key);
    bytes.extend_from_slice(&proposal.proposed_family.seed.to_le_bytes());
    bytes.extend_from_slice(&proposal.proposed_family.dimension.to_le_bytes());
    bytes.extend_from_slice(&proposal.nonce);
    bytes
}
