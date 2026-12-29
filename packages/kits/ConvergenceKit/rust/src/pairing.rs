//! Federation pairing value types (paper section 9.2). Two estates
//! share a hyperplane family so their 256-bit fingerprints are directly
//! comparable across the federation.
//!
//! This module defines the Codable proposal/acceptance types and a
//! canonical byte helper. It does not implement negotiation, signing,
//! or verification; those are caller responsibilities.

mod hyperplane_family_spec;
mod pairing_acceptance;
mod pairing_proposal;
mod proposal_signing_bytes;

pub use hyperplane_family_spec::HyperplaneFamilySpec;
pub use pairing_acceptance::PairingAcceptance;
pub use pairing_proposal::PairingProposal;
pub use proposal_signing_bytes::proposal_signing_bytes;
