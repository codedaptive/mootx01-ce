use super::canonical_encoder::CanonicalEncoder;
use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use crate::ServingProfile;

impl FirstPartyAuthProtocol {
    #[allow(clippy::too_many_arguments)]
    pub fn session_transcript(
        descriptor_digest: &[u8],
        provider_identifier: &str,
        service_identifier: &str,
        endpoint: &str,
        instance_identifier: [u8; 16],
        estate_identifier: [u8; 16],
        binary_version: &str,
        descriptor_schema_version: i64,
        contract_revision: i64,
        mcp_protocol_version: &str,
        credential_generation: u64,
        descriptor_generation: u64,
        client_nonce: &[u8],
        server_nonce: &[u8],
        session_identifier: &[u8],
        issued_at: u64,
        idle_expiry: u64,
        absolute_expiry: u64,
        profile: &ServingProfile,
    ) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_string(&profile.session_domain);
        encoder.append_bytes(descriptor_digest);
        encoder.append_string(provider_identifier);
        encoder.append_string(service_identifier);
        encoder.append_string(endpoint);
        encoder.append_uuid(instance_identifier);
        encoder.append_uuid(estate_identifier);
        encoder.append_string(binary_version);
        encoder.append_u64(u64::from_be_bytes(descriptor_schema_version.to_be_bytes()));
        encoder.append_u64(u64::from_be_bytes(contract_revision.to_be_bytes()));
        encoder.append_string(mcp_protocol_version);
        encoder.append_u64(credential_generation);
        encoder.append_u64(descriptor_generation);
        encoder.append_bytes(client_nonce);
        encoder.append_bytes(server_nonce);
        encoder.append_bytes(session_identifier);
        encoder.append_u64(issued_at);
        encoder.append_u64(idle_expiry);
        encoder.append_u64(absolute_expiry);
        encoder.into_bytes()
    }
}
