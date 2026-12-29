use super::canonical_encoder::CanonicalEncoder;
use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use crate::ServingProfile;

impl FirstPartyAuthProtocol {
    pub fn server_proof(auth_key: &[u8], transcript: &[u8], profile: &ServingProfile) -> Vec<u8> {
        substrate_kernel::hkdf::hmac(
            auth_key,
            &domain_prefixed(&profile.server_proof_domain, transcript),
        )
        .to_vec()
    }

    pub fn client_proof(auth_key: &[u8], transcript: &[u8], profile: &ServingProfile) -> Vec<u8> {
        substrate_kernel::hkdf::hmac(
            auth_key,
            &domain_prefixed(&profile.client_proof_domain, transcript),
        )
        .to_vec()
    }

    pub fn establishment_proof(
        session_key: &[u8],
        transcript: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        substrate_kernel::hkdf::hmac(
            session_key,
            &domain_prefixed(&profile.established_domain, transcript),
        )
        .to_vec()
    }
}

fn domain_prefixed(domain: &str, body: &[u8]) -> Vec<u8> {
    let mut encoder = CanonicalEncoder::new();
    encoder.append_string(domain);
    let mut bytes = encoder.into_bytes();
    bytes.extend_from_slice(body);
    bytes
}
