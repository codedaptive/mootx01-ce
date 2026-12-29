use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use crate::ServingProfile;

impl FirstPartyAuthProtocol {
    pub fn descriptor_key(installation_root: &[u8], profile: &ServingProfile) -> Vec<u8> {
        substrate_kernel::hkdf::derive_key_with_byte_salt(
            installation_root,
            &[0u8; 32],
            profile.descriptor_domain.as_bytes(),
            Self::MAC_BYTE_COUNT,
        )
    }

    pub fn auth_key(
        installation_root: &[u8],
        descriptor_digest: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        substrate_kernel::hkdf::derive_key_with_byte_salt(
            installation_root,
            descriptor_digest,
            profile.auth_domain.as_bytes(),
            Self::MAC_BYTE_COUNT,
        )
    }

    pub fn session_key(
        installation_root: &[u8],
        transcript: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        substrate_kernel::hkdf::derive_key_with_byte_salt(
            installation_root,
            &substrate_kernel::sha256::hash(transcript),
            profile.session_key_domain.as_bytes(),
            Self::MAC_BYTE_COUNT,
        )
    }
}
