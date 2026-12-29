use super::canonical_encoder::CanonicalEncoder;
use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use crate::ServingProfile;

impl FirstPartyAuthProtocol {
    #[allow(clippy::too_many_arguments)]
    pub fn request_mac(
        session_key: &[u8],
        session_identifier: &[u8],
        sequence: u64,
        method: &str,
        path: &str,
        content_type: &str,
        body: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_string(&profile.request_domain);
        encoder.append_bytes(session_identifier);
        encoder.append_u64(sequence);
        encoder.append_string(method);
        encoder.append_string(path);
        encoder.append_string(content_type);
        encoder.append_bytes(&substrate_kernel::sha256::hash(body));
        substrate_kernel::hkdf::hmac(session_key, encoder.bytes()).to_vec()
    }

    pub fn response_mac(
        session_key: &[u8],
        session_identifier: &[u8],
        sequence: u64,
        status: u16,
        content_type: &str,
        body: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_string(&profile.response_domain);
        encoder.append_bytes(session_identifier);
        encoder.append_u64(sequence);
        encoder.append_u16(status);
        encoder.append_string(content_type);
        encoder.append_bytes(&substrate_kernel::sha256::hash(body));
        substrate_kernel::hkdf::hmac(session_key, encoder.bytes()).to_vec()
    }
}
